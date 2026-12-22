#include<bits/stdc++.h>
using namespace std;
namespace fs=std::filesystem;
using B=uint8_t;
using Bytes=vector<B>;
using Map=array<array<B,144>,144>;
int get(const Bytes& b,int p,int n=2){int v=0;for(int i=n-1;i>=0;i--)v=v*256+b.at(p+i);return v;}
void put(Bytes &b,int p,int v){for(int i=0;i<4;i++){b.at(p+i)=v&255;v>>=8;}}
struct Sheet{
 Bytes b;
 int w,h,n,fmt,base;
 Sheet(fs::path p){
  ifstream f(p,ios::binary);if(!f)throw runtime_error(p.string());
  b.assign(istreambuf_iterator<char>(f),{});
  w=get(b,20);h=get(b,22);n=get(b,8,4);fmt=get(b,24);base=38+4*get(b,30,4);
  assert(w==144&&h==n*8*144&&get(b,4,4)==8&&(fmt==1||fmt==3||fmt==7));
 }
 Map frame(int i)const{
  Map m={};for(int y=0;y<144;y++){
    int p=base+get(b,base+4*(i*144+y),4);
    for(int x=0;x<144;){
     int skip=b.at(p++),len=b.at(p++);x+=skip;
     assert(x+len<=144&&skip+len>0);
     for(int j=0;j<len;j++){
      int v=255;
      if(fmt==1){int z=38+b.at(p++)*4;v=60+(b[z]+b[z+1]*2+b[z+2])/6;}
      if(fmt==3){v=(get(b,p)>>5&31)*6+55;p+=2;}
      m[y][x++]=v;
     }
    }
  }return m;
 }
};
struct Box{
 int l=144,t=144,r=-1,b=-1,count=0;
 Box(const Map&m){for(int y=0;y<144;y++)for(int x=0;x<144;x++)if(m[y][x]){
 l=min(l,x);r=max(r,x);t=min(t,y);b=max(b,y);count++;}}
 void print(){cout<<l<<"-"<<r<<" "<<t<<"-"<<b<<" #"<<count<<" ";}
};
string dir;
// Native type-7 shadow runs, direction-major like the source indexed sheets.
Map project(const Map& body,const Map& contact,const string& name,int row,int total) {
 const string pose=name.substr(name.find('_',3)+1);
 bool water=pose=="swim"||pose=="sink"||pose=="float"||pose=="dart"||pose=="surge";
 bool dead=pose=="die"||pose=="sink"||pose=="fall"||pose=="burst";
 double t=row/double(total-1);
 auto smooth=[](double t){t=clamp(t,0.,1.);return t*t*(3-2*t);};
 double elevation=pose=="fly"||pose=="bolt"||pose=="passage"?1.:
     pose=="takeoff"?smooth((t-.18)*1.46):pose=="land"?1-smooth(t*1.41):
     pose=="fall"?1-smooth(t*2.35):0.;
 Map shadow={}; Box box(body),prior(contact);
 if(!box.count || (dead&&box.count<18))return shadow;
 auto stamp=[&](double x,double y){
     int i=lround(x),j=lround(y);
     if(i>0&&i<143&&j>0&&j<143)shadow[j][i]=255;
 };
 if(water){
    // Isolate the breaking surface. Project the emerged part toward the light's far side.
    double surface=name.find("mw_kimquy_")==0?99:96;
    double sink=pose=="sink"?smooth((t-.1)*1.25):0.;
    for(int y=max(0,box.t);y<=min(103,box.b);y++)for(int x=box.l;x<=box.r;x++){
        if(!body[y][x])continue;
        int connected=0;
        for(int i=-1;i<=1;i++)for(int j=-1;j<=1;j++)
            if(body[clamp(y+i,0,143)][clamp(x+j,0,143)])connected++;
        if(connected<5)continue;
        double height=surface-y;
        double sx=72+(x-72)*(1.-.56*sink)+(.64*max(0.,height)+3)*(1-sink);
        double sy=surface-height*.34*(1-sink)+1;
        stamp(sx,sy);
    }
    // Shallow, broken penumbra; fixed pattern does not boil when the actor is idle.
    auto unbroken=shadow;
    for(int y=1;y<143;y++)for(int x=1;x<143;x++)if(shadow[y][x]){
        bool edge=!unbroken[y-1][x]||!unbroken[y+1][x];
        if((edge && (x+2*y)%5==0) || (sink>.45 && ((x+y)&1)) || sink>.97)shadow[y][x]=0;
    }
 }else{
    // Keep 3D foot contacts and the directional foreshortening of the original rig.
    // Extend exposed silhouettes to the right, pinning pixels under the feet.
    double falloff=dead?1-smooth((t-.12)*1.65):1;
    double base=clamp(box.b,91,101);
    double b=box.count?base:92;
    double center=.5*(box.l+box.r);
    double reach=clamp((base-box.t)*.17,3.0,10.5);
    for(int y=prior.t;y<=prior.b;y++)for(int x=prior.l;x<=prior.r;x++)if(contact[y][x]){
        double exposed=smooth(max((x-center-2)/23.,(b-y-1)/14.));
        double push=exposed*reach*falloff*(1-elevation*.72);
        double px=x+min(push,(142.-x)*.58),py=y-exposed*2.6*falloff*(1-elevation);
        stamp(px,py);
        if(x<143&&contact[y][x+1])stamp(px+.58,py);
        if(y>0&&contact[y-1][x])stamp(px,py-.56);
    }
    // Contact darkening below legs, tails and low-slung armour; no broad disk.
    if(elevation<.96 && !(dead && t>.86)){
        double line=dead?min(box.b,106):min(box.b,102);
        for(int x=box.l;x<=box.r;x++){
            int y=box.b;
            while(y>=box.t&&!body[y][x])y--;
            if(y<line-5||y<box.t||y>line+2||y<85)continue;
            double offset=clamp((line-y)*.51,0.,2.8);
            for(int j=0;j<=2;j++){
               stamp(x+offset+j,y+1);
               if(line-y<=3)stamp(x+offset+j,y+2);
            }
        }
    }
    // Some spells have detached particles; don't project them as detached creatures.
    if(!prior.count && !dead){
        for(int y=box.t;y<=box.b;y++)for(int x=box.l;x<=box.r;x++)if(body[y][x]){
            double h=clamp(b-y,0.,64.);
            stamp(x+h*.68,b-h*.35);
        }
    }
 }
 // Fill one-pixel cracks in solid regions of the projected mask.
 if(!water){
    auto src=shadow;
    for(int y=1;y<143;y++)for(int x=1;x<143;x++)if(!src[y][x]){
       int adjacent=!!src[y][x-1]+!!src[y][x+1]+!!src[y-1][x]+!!src[y+1][x];
       if(adjacent>=3)shadow[y][x]=255;
    }
 }
 return shadow;
}
void encode(Bytes& output,const Map&m,int i){
 for(int y=0;y<144;y++){
    put(output,38+4*(i*144+y),output.size()-38);
    for(int x=0;x<144;){
        int a=x;
        while(x<144&&!m[y][x])x++;
        output.push_back(x-a);
        int b=x;
        while(x<144&&m[y][x])x++;
        output.push_back(x-b);
    }
 }
}
int main(int argc,char**argv){
 if(argc!=3)return 1;
 dir=string(argv[1])+"/";fs::path dest=argv[2];fs::create_directories(dest);
 int frames=0,wet=0,changed=0,sheets=0,blank=0;
 vector<fs::path> paths;
 for(auto&entry:fs::directory_iterator(dir))if(entry.path().extension()==".rle" && entry.path().stem().string().ends_with("_s")) paths.push_back(entry.path());
 sort(paths.begin(),paths.end());
 for(auto&p:paths){
   string name=p.stem().string();name.resize(name.size()-2);
   Sheet a(dir+name+".rle"),old(p);assert(old.n==a.n&&old.fmt==7);
   Bytes out(old.b.begin(),old.b.begin()+38);out.resize(38+old.h*4);
   int from=0,to=0,diff=0;
   for(int i=0;i<8*a.n;i++){
     auto m=a.frame(i),s=old.frame(i);
     auto h=project(m,s,name,i%a.n,a.n);
     int p0=Box(s).count,p1=Box(h).count;
     if(!p0&&p1)wet++;
     if(!p1)blank++;
     if(s!=h)diff++;
     from+=p0;to+=p1;
     encode(out,h,i);
   }
   if(!diff||!to)cerr<<"Check "<<name<<" "<<from<<" -> "<<to<<endl;
   ofstream f(dest/p.filename(),ios::binary);f.write((char*)out.data(),out.size());f.close();
   Sheet verify(dest/p.filename());
   for(int i=0;i<8*a.n;i++)assert(verify.frame(i)==project(a.frame(i),old.frame(i),name,i%a.n,a.n));
   cout<<name<<" "<<diff<<" "<<8*a.n<<" "<<from<<" "<<to<<"\n";
   changed+=diff;frames+=a.n*8;sheets++;
 }
 cerr<<sheets<<" sheets, "<<frames<<" frames, changed "<<changed<<" previously empty restored "<<wet<<", blank "<<blank<<"\n";
 assert(sheets==245);
}

