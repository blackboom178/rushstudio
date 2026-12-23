import math,subprocess
def rnd(pts,rs,n=14):
    """round polygon corners"""
    out=[];N=len(pts)
    for i in range(N):
        p0,p1,p2=pts[i-1],pts[i],pts[(i+1)%N];r=rs[i]
        if r==0: out.append(p1);continue
        a=(p0[0]-p1[0],p0[1]-p1[1]);b=(p2[0]-p1[0],p2[1]-p1[1])
        la,lb=math.hypot(*a),math.hypot(*b);a=(a[0]/la,a[1]/la);b=(b[0]/lb,b[1]/lb)
        ang=math.acos(max(-1,min(1,a[0]*b[0]+a[1]*b[1])));t=min(r/math.tan(ang/2),la*.49,lb*.49);r=t*math.tan(ang/2)
        bis=(a[0]+b[0],a[1]+b[1]);lbi=math.hypot(*bis);d=r/math.sin(ang/2)
        c=(p1[0]+bis[0]/lbi*d,p1[1]+bis[1]/lbi*d)
        s=(p1[0]+a[0]*t,p1[1]+a[1]*t);e=(p1[0]+b[0]*t,p1[1]+b[1]*t)
        a0=math.atan2(s[1]-c[1],s[0]-c[0]);a1=math.atan2(e[1]-c[1],e[0]-c[0]);da=(a1-a0+math.pi)%(2*math.pi)-math.pi
        for k in range(n+1): out.append((c[0]+r*math.cos(a0+da*k/n),c[1]+r*math.sin(a0+da*k/n)))
    return out
def hexmix(a,b,t):
    A=[int(a[i:i+2],16) for i in(1,3,5)];B=[int(b[i:i+2],16) for i in(1,3,5)]
    return '#%02X%02X%02X'%tuple(round(x+(y-x)*t) for x,y in zip(A,B))
def build(yaw,pitch,depth,side,front,bg,ramp,scale,cx,cy,name,play_fill=None):
    # glyph in unit coords, y down, centred at 0
    body=rnd([(-250,-300),(90,-300),(250,-190),(250,-20),(150,60),(262,300),(92,300),(-10,80),(-100,80),(-100,300),(-250,300)],[46,150,120,120,34,40,40,30,18,40,40])
    hole=rnd([(-104,-214),(124,-112),(-104,-10)],[24,22,24])
    cyw,sy=math.cos(yaw),math.sin(yaw);cp,sp=math.cos(pitch),math.sin(pitch)
    def P(x,y,z):
        X=x*cyw+z*sy;Z=-x*sy+z*cyw;Y=y*cp-Z*sp;Z2=y*sp+Z*cp
        return (cx+X*scale,cy+Y*scale,Z2)
    quads=[]
    for ring,flip in((body,1),(hole,-1)):
        N=len(ring); dep=depth if flip==1 else 46
        area=sum(ring[i][0]*ring[(i+1)%N][1]-ring[(i+1)%N][0]*ring[i][1] for i in range(N))
        o=1 if area>0 else -1
        for i in range(N):
            a,b=ring[i],ring[(i+1)%N];dx,dy=b[0]-a[0],b[1]-a[1];l=math.hypot(dx,dy)
            if l<1e-6: continue
            n=(dy/l*o*flip,-dx/l*o*flip,0)
            Nz=(-n[0]*sy)*cp+n[1]*sp   # view-space z of normal (camera looks +z)
            if Nz>=0: continue
            # light from upper-left-front
            Nx=n[0]*cyw;Ny=n[1]*cp-(-n[0]*sy)*sp
            lit=max(0,min(1,.5+.5*(-Ny*.92+Nx*.12)))
            q=[P(a[0],a[1],0),P(b[0],b[1],0),P(b[0],b[1],dep),P(a[0],a[1],dep)]
            quads.append((sum(p[2] for p in q)/4,q,hexmix(side[0],side[1],lit)))
    quads.sort(key=lambda t:-t[0])
    path=lambda r:'M'+'L'.join('%.1f %.1f'%P(x,y,0)[:2] for x,y in r)+'Z'
    s=''.join('<path d="M'+'L'.join('%.1f %.1f'%p[:2] for p in q)+f'Z" fill="{c}" stroke="{c}" stroke-width="1.4"/>' for _,q,c in quads)
    grad=lambda id,a,b,x2=0,y2=1:f'<linearGradient id="{id}" x1="0" y1="0" x2="{x2}" y2="{y2}"><stop offset="0" stop-color="{a}"/><stop offset="1" stop-color="{b}"/></linearGradient>'
    back='M'+'L'.join('%.1f %.1f'%P(x,y,46)[:2] for x,y in hole)+'Z'
    glyph=f'<path d="{path(hole)}" fill="{side[0]}"/><path d="{back}" fill="url(#p)"/>{s}<path fill-rule="evenodd" d="{path(body)}{path(hole)}" fill="url(#f)"/>'
    defs=grad('p','#2F6BFF','#5E9BFF')+grad('b',*bg)+grad('f',*front)+'<radialGradient id="g" cx=".5" cy=".08" r=".9"><stop offset="0" stop-color="#fff" stop-opacity=".09"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></radialGradient>'
    tile='M512 0C870 0 1024 154 1024 512S870 1024 512 1024 0 870 0 512 154 0 512 0Z'
    svg=f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><defs>{defs}<clipPath id="t"><path d="{tile}"/></clipPath></defs><g clip-path="url(#t)"><rect width="1024" height="1024" fill="url(#b)"/><rect width="1024" height="1024" fill="url(#g)"/>{glyph}</g></svg>'
    open(name+'.svg','w').write(svg)
    for z in(320,48):subprocess.run(['rsvg-convert','-w',str(z),name+'.svg','-o',f'{name}{z}.png'])
if __name__=='__main__':
    build(-.5,.36,190,('#0B2BC0','#77ABFF'),('#FFFFFF','#DCE7FF'),('#24262D','#07080A'),None,1.06,556,492,'F')
    build(-.5,.36,190,('#0B2BC0','#77ABFF'),('#FFFFFF','#DCE7FF'),('#24262D','#07080A'),None,.74,540,496,'FA')
