const enc=new TextEncoder(), dec=new TextDecoder();
const TRIAL=72*3600, VIP_GRACE=24*3600, TRIAL_GRACE=3600;
const MACHINE=/^BT(?:-[0-9A-F]{6}){4}$/;
const NONCE=/^[A-Za-z0-9_-]{22}$/;
const HASH=/^[a-f0-9]{64}$/;
function buildAllowed(env,hash){return typeof hash==='string'&&HASH.test(hash)&&typeof env.APP_SHA256==='string'&&env.APP_SHA256.split(',').map(s=>s.trim().toLowerCase()).includes(hash);}
function b64(bytes){return btoa(String.fromCharCode(...new Uint8Array(bytes))).replace(/\+/g,'-').replace(/\//g,'_').replace(/=+$/,'')}
function from64(text){if(typeof text!=='string'||!/^[A-Za-z0-9_-]+$/.test(text))throw Error('bad encoding');return Uint8Array.from(atob(text.replace(/-/g,'+').replace(/_/g,'/').padEnd(Math.ceil(text.length/4)*4,'=')), c=>c.charCodeAt(0))}
function json(body,status=200){return Response.json(body,{status,headers:{'Cache-Control':'no-store','X-Content-Type-Options':'nosniff'}})}
async function readSmall(req){
  const reader=req.body?.getReader(); if(!reader)throw Error('missing body');
  const chunks=[];let size=0;while(true){const {value,done}=await reader.read();if(done)break;size+=value.byteLength;if(size>4096){await reader.cancel();throw Error('body too large')}chunks.push(value)}
  const bytes=new Uint8Array(size);let offset=0;for(const c of chunks){bytes.set(c,offset);offset+=c.length}
  return JSON.parse(dec.decode(bytes));
}
async function validVip(pub,code,key){
  if(typeof key!=='string'||!/^BT1\.[A-Za-z0-9_-]{86}$/.test(key))return false;
  const sig=from64(key.slice(4)); if(sig.length!==64)return false;
  return crypto.subtle.verify('Ed25519',pub,sig,enc.encode('BilTube License v1 lifetime\n'+code));
}
export async function checkLicense(input,env,now=Math.floor(Date.now()/1000)){
  const {machine,nonce,key='',trial_start,app_sha256}=input??{};
  if(!buildAllowed(env,app_sha256))throw Error('unapproved build');
  if(typeof machine!=='string'||!MACHINE.test(machine)||typeof nonce!=='string'||!NONCE.test(nonce)||typeof key!=='string'||key.length>100)throw Error('bad request');
  const vipPub=await crypto.subtle.importKey('raw',from64(env.VIP_PUBLIC_KEY),{name:'Ed25519'},false,['verify']);
  const signer=await crypto.subtle.importKey('pkcs8',from64(env.LEASE_PRIVATE_KEY),{name:'Ed25519'},false,['sign']);
  const vip=await validVip(vipPub,machine,key);
  const hash=b64(await crypto.subtle.digest('SHA-256',enc.encode('BilTube-D1-v1\n'+machine)));
  // A local historical start can only shorten the trial, never extend the server's record.
  const start=Number.isSafeInteger(trial_start)&&trial_start>0?Math.min(trial_start,now):now;
  const row=await env.DB.prepare('INSERT INTO entitlements (machine_hash, trial_start) VALUES (?, ?) ON CONFLICT(machine_hash) DO UPDATE SET trial_start = MIN(entitlements.trial_start, excluded.trial_start) RETURNING trial_start, blocked').bind(hash,start).first();
  if(!row||!Number.isSafeInteger(row.trial_start))throw Error('database unavailable');
  const trialEnd=row.trial_start+TRIAL;
  const kind=row.blocked?'expired':vip?'vip':now<trialEnd?'trial':'expired';
  const expires=kind==='vip'?now+VIP_GRACE:kind==='trial'?Math.min(now+TRIAL_GRACE,trialEnd):now+300;
  const payload=enc.encode(JSON.stringify({v:1,machine,kind,issued:now,expires,trial_end:trialEnd,nonce,app_sha256}));
  const sig=await crypto.subtle.sign('Ed25519',signer,payload);
  return {lease:b64(payload)+'.'+b64(sig)};
}
export default {async fetch(request,env){
  const url=new URL(request.url);
  if(url.pathname!=='/v1/check')return json({error:'not_found'},404);
  if(request.method!=='POST')return json({error:'method_not_allowed'},405);
  if(!request.headers.get('content-type')?.startsWith('application/json'))return json({error:'bad_request'},400);
  let input;try{input=await readSmall(request);if(!input||typeof input!=='object'||Array.isArray(input)||typeof input.machine!=='string'||!MACHINE.test(input.machine)||typeof input.nonce!=='string'||!NONCE.test(input.nonce)||('key' in input&&(typeof input.key!=='string'||input.key.length>100)))return json({error:'bad_request'},400)}catch{return json({error:'bad_request'},400)}
  if(!buildAllowed(env,input.app_sha256))return json({error:'unapproved_build'},403);
  try{return json(await checkLicense(input,env))}catch{return json({error:'service_unavailable'},503)}
}};
