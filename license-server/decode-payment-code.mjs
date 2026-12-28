// BilTube owner helper. Does not create or read any license signing key.
import {createInterface} from 'node:readline/promises';
import {stdin, stdout} from 'node:process';
import {pathToFileURL} from 'node:url';

export function decodePaymentCode(input){
  const s=String(input).toUpperCase().replace(/\s+/g,'');
  if(!/^DKVIP[0-9A-Z]{19}$/.test(s))throw Error('Sai định dạng DKVIP + 19 ký tự.');
  let n=0n;
  for(const c of s.slice(5))n=n*36n+BigInt(parseInt(c,36));
  if(n>=(1n<<96n))throw Error('Mã vượt quá phạm vi mã máy.');
  const h=n.toString(16).toUpperCase().padStart(24,'0');
  return 'BT-'+h.match(/.{6}/g).join('-');
}

if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){
  const rl=createInterface({input:stdin,output:stdout});
  try{
    const input=process.argv.length>2?process.argv.slice(2).join(' '):await rl.question('Dán nội dung DKVIP: ');
    console.log('\nMã máy để tạo key VIP: '+decodePaymentCode(input));
  }catch(e){console.error(e.message);process.exitCode=1;}
  finally{rl.close();}
}
