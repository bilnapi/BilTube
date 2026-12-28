import test from 'node:test';
import assert from 'node:assert/strict';
import {decodePaymentCode} from './decode-payment-code.mjs';

test('round trip full 96-bit code, including leading zeroes',()=>{
  for(const h of ['0'.repeat(24),'ABCDEF123456ABCDEF123456','F'.repeat(24),'000001FFFFFF123456ABCDEF']){
    const code=BigInt('0x'+h).toString(36).toUpperCase().padStart(19,'0');
    assert.equal(code.length,19);
    const expected='BT-'+h.match(/.{6}/g).join('-');
    assert.equal(decodePaymentCode('DKVIP '+code),expected);
    assert.equal(decodePaymentCode('dkvip'+code.toLowerCase()),expected);
  }
});
test('reject bad/truncated/out of range transfer references',()=>{
  for(const x of ['DKVIP','DKVIP 123','DKVIP '+'Z'.repeat(19),'WRONG '+'0'.repeat(19),'DKVIP '+'0'.repeat(18)+'!'])
    assert.throws(()=>decodePaymentCode(x));
});
