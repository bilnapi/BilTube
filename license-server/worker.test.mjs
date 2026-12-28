import test from 'node:test';
import assert from 'node:assert/strict';
import { DatabaseSync } from 'node:sqlite';
import { readFileSync } from 'node:fs';
import worker,{checkLicense} from './worker.mjs';

const enc=new TextEncoder(),dec=new TextDecoder();
const b64=b=>Buffer.from(b).toString('base64url');
const code='BT-ABCDEF-123456-ABCDEF-123456',other='BT-ABCDEF-123456-ABCDEF-123457';
const now=1800000000, nonce='abcdefghijklmnopqrstuv',app_sha256='a'.repeat(64);
async function fixture(){
  const vip=await crypto.subtle.generateKey('Ed25519',true,['sign','verify']);
  const lease=await crypto.subtle.generateKey('Ed25519',true,['sign','verify']);
  const sqlite=new DatabaseSync(':memory:');
  sqlite.exec(readFileSync(new URL('./schema.sql',import.meta.url),'utf8'));
  const env={APP_SHA256:app_sha256,VIP_PUBLIC_KEY:b64(await crypto.subtle.exportKey('raw',vip.publicKey)),LEASE_PRIVATE_KEY:b64(await crypto.subtle.exportKey('pkcs8',lease.privateKey)),
    DB:{prepare(sql){return {bind(...args){return {first:async()=>sqlite.prepare(sql).get(...args)}}}}}};
  const payload=async response=>{
    const [data,sig]=response.lease.split('.'), bytes=Buffer.from(data,'base64url');
    assert.equal(await crypto.subtle.verify('Ed25519',lease.publicKey,Buffer.from(sig,'base64url'),bytes),true);
    return JSON.parse(dec.decode(bytes));
  };
  const key=async machine=>'BT1.'+b64(await crypto.subtle.sign('Ed25519',vip.privateKey,enc.encode('BilTube License v1 lifetime\n'+machine)));
  return {env,sqlite,payload,key};
}
test('trial stays anchored to server time after reinstall; lease expires at 1h',async()=>{
 const {env,payload}=await fixture();
 const a=await payload(await checkLicense({machine:code,nonce,app_sha256,trial_start:now},env,now));
 const b=await payload(await checkLicense({machine:code,nonce,app_sha256,trial_start:now+86400},env,now+86400));
 assert.equal(a.kind,'trial');assert.equal(a.expires,now+3600);assert.equal(a.trial_end,b.trial_end);
 const end=await payload(await checkLicense({machine:code,nonce,app_sha256,trial_start:now+259200},env,now+259200));
 assert.equal(end.kind,'expired');
});
test('migration honors earlier local trial and clamps lease before trial ends',async()=>{
 const {env,payload}=await fixture();
 const a=await payload(await checkLicense({machine:code,nonce,app_sha256,trial_start:now-259190},env,now));
 assert.equal(a.trial_end,now+10);assert.equal(a.expires,now+10);
});
test('existing VIP signature verifies and can renew after trial expiration',async()=>{
 const {env,payload,key}=await fixture();
 await checkLicense({machine:code,nonce,app_sha256},env,now);
 const a=await payload(await checkLicense({machine:code,nonce,app_sha256,key:await key(code)},env,now+999999));
 assert.equal(a.kind,'vip');assert.equal(a.expires-a.issued,86400);assert.equal(a.nonce,nonce);
 const b=await payload(await checkLicense({machine:code,nonce,app_sha256,key:await key(other)},env,now+999999));
 assert.equal(b.kind,'expired');
});
test('server deny overrides an otherwise valid VIP key',async()=>{
 const {env,payload,key,sqlite}=await fixture();
 await checkLicense({machine:code,nonce,app_sha256},env,now);
 sqlite.exec('UPDATE entitlements SET blocked=1');
 assert.equal((await payload(await checkLicense({machine:code,nonce,app_sha256,key:await key(code)},env,now+1))).kind,'expired');
});
test('bad request and routes return no lease',async()=>{
 const {env}=await fixture();
 const res=await worker.fetch(new Request('https://example.test/v1/check',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({machine:'invalid',nonce})}),env);
 assert.equal(res.status,400);assert.equal((await res.json()).lease,undefined);
});

test('unapproved executable hash cannot obtain a lease',async()=>{
 const {env}=await fixture();
 const res=await worker.fetch(new Request('https://example.test/v1/check',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({machine:code,nonce,app_sha256:'b'.repeat(64)})}),env);
 assert.equal(res.status,403);assert.equal((await res.json()).lease,undefined);
});

test('an existing server record cannot be shortened by a later request',async()=>{
  const {env,payload}=await fixture();
  const a=await payload(await checkLicense({machine:code,nonce,app_sha256,trial_start:now},env,now));
  const b=await payload(await checkLicense({machine:code,nonce,app_sha256,trial_start:1},env,now+60));
  assert.equal(a.trial_end,b.trial_end);assert.equal(b.kind,'trial');
});
