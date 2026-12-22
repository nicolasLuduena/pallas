use pallas_crypto::kes::summed_kes::*;
use pallas_crypto::kes::traits::*;
fn main(){
 let mut b=[0u8;Sum1Kes::SIZE+4]; let mut s=[0u8;32]; let (sk,pk)=Sum1Kes::keygen(&mut b,&mut s);
 println!("{}",serde_json::to_string(&pk).unwrap()); println!("{}",serde_json::to_string(&sk.sign(b"tolon")).unwrap());
 let mut b=[0u8;Sum1CompactKes::SIZE+4]; let mut s=[0u8;32]; let (sk,_)=Sum1CompactKes::keygen(&mut b,&mut s);
 println!("{}",serde_json::to_string(&sk.sign(b"tolon")).unwrap());
}
