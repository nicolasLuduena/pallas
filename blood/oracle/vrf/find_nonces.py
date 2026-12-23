"""Finds the epoch nonce of real blocks by trying candidates against their VRF proof.

usage: find_nonces.py DIR_WITH_node.so CANDIDATES.txt BLOCK...

CANDIDATES.txt has one 64-digit hex string per line; grepping other implementations for them is how
the nonces in chain_tests.blood were found. A BLOCK is hex text in its era wrapper, as in test_data.
"""
import ctypes, hashlib, os, sys


def item(b,i):
    """returns (value,end); arrays list, maps list of pairs, bytes"""
    m,a=b[i]>>5,b[i]&31; i+=1
    if a<24: n=a
    elif a<28: k=1<<(a-24); n=int.from_bytes(b[i:i+k],'big'); i+=k
    else: n=None
    if m==0: return n,i
    if m==1: return -1-n,i
    if m in(2,3):
        if n is None:
            o=b''
            while b[i]!=0xff: v,i=item(b,i); o+=v if isinstance(v,bytes) else v.encode()
            return o,i+1
        return (b[i:i+n] if m==2 else b[i:i+n].decode('utf8','replace')),i+n
    if m==4:
        o=[]
        while (n is None and b[i]!=0xff) or (n is not None and len(o)<n): v,i=item(b,i); o.append(v)
        return o,i+(n is None)
    if m==5:
        o=[]
        while (n is None and b[i]!=0xff) or (n is not None and len(o)<n):
            k,i=item(b,i); v,i=item(b,i); o.append((k,v))
        return o,i+(n is None)
    if m==6: return item(b,i)
    return ('s',n),i
def header(raw):
    """raw block [era,[header,...]]: (era, header body raw, body, sig)"""
    # find header slice
    i=1; era,i=item(raw,i)
    assert raw[i]>>5==4; i+=1  # block array
    i0=i; h,j=item(raw,i)
    # header = array(2): body starts at i0+1
    hb,e=item(raw,i0+1)
    return era,raw[i0+1:e],hb,h[1]


node = ctypes.CDLL(os.path.join(sys.argv[1], "node.so"))
candidates = [bytes.fromhex(x) for x in open(sys.argv[2]).read().split()]
b2 = lambda x: hashlib.blake2b(x, digest_size=32).digest()
zero = b2(bytes(8))
for path in sys.argv[3:]:
    era, _, body, _ = header(bytes.fromhex(open(path).read().strip()))
    slot, key, proof = body[1], body[4], body[5][1]
    for nonce in candidates:
        alpha = b2(slot.to_bytes(8, "big") + nonce)
        if era < 6:
            alpha = bytes(a ^ b for a, b in zip(alpha, zero))
        out = ctypes.create_string_buffer(64)
        if node.crypto_vrf_ietfdraft03_verify(out, key, proof, alpha, ctypes.c_ulonglong(32)) == 0:
            print(os.path.basename(path), "era", era, "slot", slot, nonce.hex())
