#include <stdio.h>
#include <string.h>
#include <sodium.h>
int cryptonite_ed25519_sign_open(const unsigned char*,size_t,const unsigned char*,const unsigned char*);
int crypton_ed25519_sign_open(const unsigned char*,size_t,const unsigned char*,const unsigned char*);
static int nib(int c){return c<='9'?c-'0':c-'a'+10;}
static size_t rd(const char*h,unsigned char*o){size_t n=0;if(*h=='-')return 0;while(h[0]&&h[1]){o[n++]=nib(h[0])<<4|nib(h[1]);h+=2;}return n;}
int main(void){static char l[300],m[9000],k[200],s[300];static unsigned char M[5000],K[200],S[200];sodium_init();
while(scanf("%299s %8999s %199s %299s",l,m,k,s)==4){size_t n=rd(m,M);if(rd(k,K)!=32||rd(s,S)!=64)return 2;
int a=!crypto_sign_ed25519_verify_detached(S,M,n,K),b=!cryptonite_ed25519_sign_open(M,n,K,S),c=!crypton_ed25519_sign_open(M,n,K,S);
if(b!=c){fprintf(stderr,"donna versions differ %s\n",l);return 3;}
printf("%s %s %s %s %d %d\n",l,m,k,s,a,b);}return 0;}
