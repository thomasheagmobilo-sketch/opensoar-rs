#include <math.h>
#include <stdio.h>
#include <unistd.h>
static unsigned long n[16], gross[16], sub[16];
static const char *name[16]={"sin","cos","sincos","tan","atan","atan2","hypot","asin","acos","fmod","exp","pow","log","sqrt"};
#define K(i,x) do{n[i]++; double a=fabs(x); if(a>6.3) gross[i]++; if(a!=0 && a<1e-300) sub[i]++;}while(0)
static double z_sin(double x){K(0,x);return sin(x);}
static double z_cos(double x){K(1,x);return cos(x);}
static struct __double2 z_sc(double x){K(2,x);return __sincos_stret(x);}
static double z_tan(double x){K(3,x);return tan(x);}
static double z_atan(double x){K(4,x);return atan(x);}
static double z_atan2(double y,double x){K(5,y);return atan2(y,x);}
static double z_hypot(double y,double x){K(6,y);return hypot(y,x);}
static double z_asin(double x){K(7,x);return asin(x);}
static double z_acos(double x){K(8,x);return acos(x);}
static double z_fmod(double x,double y){K(9,x);return fmod(x,y);}
static double z_exp(double x){K(10,x);return exp(x);}
static double z_pow(double x,double y){K(11,x);return pow(x,y);}
static double z_log(double x){K(12,x);return log(x);}
__attribute__((destructor)) static void aus(void){for(int i=0;i<13;i++) if(n[i]) fprintf(stderr,"%s\t%lu\tgross=%lu\n",name[i],n[i],gross[i]);}
#define I(a,b) __attribute__((used)) static struct{const void*r,*o;} i_##b __attribute__((section("__DATA,__interpose")))={(const void*)a,(const void*)b};
I(z_sin,sin) I(z_cos,cos) I(z_sc,__sincos_stret) I(z_tan,tan) I(z_atan,atan) I(z_atan2,atan2) I(z_hypot,hypot) I(z_asin,asin) I(z_acos,acos) I(z_fmod,fmod) I(z_exp,exp) I(z_pow,pow) I(z_log,log)
