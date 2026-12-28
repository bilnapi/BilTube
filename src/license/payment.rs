//! Local NAPAS VietQR for BilTube VIP. The 19-character base36 payment code
//! preserves all 96 bits of the machine ID, without punctuation or truncation.
pub const BANK_BIN:&str="970422";
pub const ACCOUNT:&str="0939908865";
pub const ACCOUNT_NAME:&str="PHAN THANH TUAN";
pub const AMOUNT:&str="200000";
const ALPHABET:&[u8;36]=b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ";

pub fn reference(machine:&str)->Option<String>{
    let parts:Vec<&str>=machine.split('-').collect();
    if parts.len()!=5 || parts[0]!="BT" || !parts[1..].iter().all(|p|p.len()==6&&p.bytes().all(|b|b.is_ascii_hexdigit())){return None;}
    let mut n=u128::from_str_radix(&parts[1..].concat(),16).ok()?;
    let mut code=[b'0';19];
    for ch in code.iter_mut().rev(){*ch=ALPHABET[(n%36) as usize];n/=36;}
    if n!=0{return None;}
    Some(format!("DKVIP {}",std::str::from_utf8(&code).ok()?))
}
fn tlv(id:&str,value:&str)->String{
    assert!(id.len()==2&&value.is_ascii()&&value.len()<=99);
    format!("{id}{:02}{value}",value.len())
}
fn crc16(value:&str)->u16{
    let mut crc=0xffffu16;
    for b in value.bytes(){
        crc^=u16::from(b)<<8;
        for _ in 0..8 {crc=if crc&0x8000!=0{(crc<<1)^0x1021}else{crc<<1};}
    }
    crc
}
pub fn payload(machine:&str)->Option<String>{
    let reference=reference(machine)?;
    let beneficiary=tlv("00",BANK_BIN)+&tlv("01",ACCOUNT);
    let account=tlv("00","A000000727")+&tlv("01",&beneficiary)+&tlv("02","QRIBFTTA");
    // Reusable per-machine QR, not a one-time payment order.
    let data=tlv("00","01")+&tlv("01","11")+&tlv("38",&account)+&tlv("53","704")
        +&tlv("54",AMOUNT)+&tlv("58","VN")+&tlv("62",&tlv("08",&reference))+"6304";
    Some(format!("{data}{:04X}",crc16(&data)))
}
#[cfg(test)]mod tests{
    use super::*;
    #[test]fn reference_is_exactly_25_and_reversible(){
        for hex in ["000000000000000000000000","ABCDEF123456ABCDEF123456","FFFFFFFFFFFFFFFFFFFFFFFF"]{
            let machine=format!("BT-{}-{}-{}-{}",&hex[..6],&hex[6..12],&hex[12..18],&hex[18..]);
            let r=reference(&machine).unwrap();
            assert_eq!(r.len(),25);
            assert_eq!(u128::from_str_radix(&r[6..],36).unwrap(),u128::from_str_radix(hex,16).unwrap());
        }
        assert!(reference("BT-invalid").is_none());
    }
    #[test]fn crc_and_payment_fields(){
        // Published CRC-16/CCITT-FALSE check vector.
        assert_eq!(crc16("123456789"),0x29B1);
        let machine="BT-ABCDEF-123456-ABCDEF-123456";
        let r=reference(machine).unwrap();let p=payload(machine).unwrap();
        assert!(p.starts_with("00020101021138"));
        assert!(p.contains("0006970422"));
        assert!(p.contains("01100939908865"));
        assert!(p.contains("530370454062000005802VN"));
        assert!(p.contains(&format!("62290825{r}")));
        let (data,crc)=p.split_at(p.len()-4);
        assert_eq!(format!("{:04X}",crc16(data)),crc);
        assert!(qrcode::QrCode::new(p.as_bytes()).is_ok());
    }
}
