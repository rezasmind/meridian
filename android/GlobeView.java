package app.meridian.mobile;

import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.*;
import android.view.View;
import android.view.animation.LinearInterpolator;

final class GlobeView extends View {
    static final int MODE_OFF = 0;
    static final int MODE_WAITING = 1;
    static final int MODE_BUSY = 2;
    static final int MODE_ON = 3;

    private static final String ALPH = "#$%()*+,-./0123456789:;=?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_`abcdefghijklmnopqrstuvwxyz{|}~";
    private static final String BLOB =
        "GX_G?TG-LF~JFvZFnkFeiF]yFL.FD@F?4F9=F5FF1NF4]F,mF%cEz]E}kE~}ErmEu{EpqEn1Ej:EmJEfDEa8EbLEeZE`PE[XE]kEPZESiET{EOqES#EMuEKyEH%EK5EF+ELIE?#E@7ECGEAKEDYEB^E39E9WE5`E8nE3dE1hE,^E/lE*bE1#E+uE27E%}D|sE)5E%9E#?E(MD}CDx7D{GDv;DyKDtADz^DuSDxbD{pDvfDq[DlQDrnDmdDkhDr*DlzDp.Dj~Di(DcxDj:De0Dh@DfDDiRD[.D_=DbLD]BD`PDZFD^TDacD[XD_gDbuDTRDWaDRVDXsDVxDQnDX0DS$DMvDQ*DO.DI~DPBDK6DNFDLJDOXDB4DHRDCHDFVDALDGiDB_DEmDH{D=gD7]D?yD8oD;}D?5D8+D;9D@ID1#D43D/)D5GD0;D3KD1OD4^D/SD-WD+[D$QD,nD%dD.$D,*D${D##CyuC})C{-C~;Cy1C|AD#OC}SCxICvMCqCCtQCw`CudCpYCvvCtzCmtChjCo,Cm0Ch$CnDCi8ClHCb2CeBC`6CcFCfTCaJCdXC_NCekC`aCcoCf}C[iCV_C]{CWqC[#C]7CW-CZ=CXBCS6CN,CTJCO@CRNCSaCNVCTsCRwCKqCFgCK-CLACG5CJECC?C=3CACC?GCBUC;KCChC=^CAlC8fC9xC7|C94C4*C5=C8LC1FC,:C/JC0^C+SC,fC/tC(nB}dC$rC*$C(*C)=C%BC(TB}JBx@BvDByRBzeBuZBxiBy{BpyBr1Bm%Bn9BqIBr[BmQBp`BiYBdOBg^BebBhpBj)BdyBh-Ba%B_+Bb9B]/B`?BaQB[GB]YB`hBXbBSWBVfBWxBW4BXHBS=BN2BL6BOFBMJBPXBKNBN]BOoBJeBMsBKwBFmBH#BBuBF)BG;BEABHOBCFBFTB?NB8DB;RB9VB=eB?wB8mB;{B?3B;7B0}B41B5EB09B3IB1MB4[B2`B5nB0dB3rB,lB%bB*pB(tB,(B-:B(0B+@B,RAzBA}PA~cAyXA|gB#uAzkA}yB#2Az(A}6Av0At4Ar8AuHAvZAqPAt_AuqAk]AnkAiaAloAn%AhwAl+Aj/Am?AnQAiGAlUAeOAcSAaWAdfAexA`nAc|Ab$Ae4A^.AW~A[2A]FAW:AZKAXOA[^A]pAWfAZtASnAQrAU$AOvAS*AT=AO2ARBAPFASTATgAGDAJRAKeAIiAGmAJ{AL3AG)AJ7AKKADEA?9ABIAC[A=QAA`A?dABrAD*A=zAB.A9)A7-A51A8AA9SA4IA7WA5[A8jA9|A,YA/hA0zA.~A-(A06A1JA,@A/NA0aA$LA)Z@~PA%_A(q@}gA$u@~yA(-A)A@~5A%E@z?@xC@vG@yU@zi@u_@xm@z#@{7@mo@r5@m+@p9@n?@qM@r`@mU@qv@gb@ef@ht@j,@d|@h0@iD@jV@eL@im@_X@]]@`k@a}@[s@a9@bM@]D@`R@XL@SB@VP@TT@Wc@Xu@Sk@X1@V5@YE@T9@O/@PC@K7@NG@OY@Pl@Kb@Np@P(@N,@Cr@G$@H8@C.@GP@ET@CX@Fg@Gy@Bo@E}@=w@@0@9$@?H@9P@=_@?q@8g@3]@4o@2s@0w@4+@5?@03@3C@1G@4U@5h@(E@,f@-x@(n@+|@-4@(*@+8@,L@#F?z:?~]?zf?}t@#,?y|?}0?~D?t.?r2?uB?vT?qJ?uk?v}?qs?u%?v9?j)?m7?nK?iA?mb?kf?ij?n0?e.?fB?a6?dF?eY?ab?dp?f(?`x?Zn?]$?^8?X.?[=?]P?XX?[g?]y?Wo?Re?Sw?Q{?P#?TG?O;?S^?Tp?Of?J[?Kn?Gv?K*?L??G3?KU?IY?G^?Cf?B|?D4??*?B8?CL?D_??T?9]?4R?8s?4{?8/?9C?7G?5K?8Y?1S?,I?/W?0j?.n?,s?19?0Q?)K=~A?%O?(b?$f?)t=~j?)0=~$?(H=v6=yF=zX=x]=yo={%=uw=z?=xC={Q=n-=rO=mE=qf=mo=p}=r5=p9=n?=jG=e;=i^=gb=ef=j,=iD=b==]2=aT=_X=]]=a}=[s=a9=T)=W7=XK=VP=Wc=Xu=Sk=X1=V5=YE=K{=PC=OY=Pl=Kb=Np=P(=N,=L0=H8=C.=GP=ET=CX=Fg=Gy=E}=G5=@/=9#=?H=;L=9P=?q=;u=?-=95=4+=5?=3C=5h=0^=4~=3(=1,=4:=-4=+8=,L=-_=(T=,u=*y=(}=-F;}0;~D;|H;zL;}Z;~m;|q;~)=#;;z1;}A;v9;t?;rC;vd;th;uz;r(;u6;vJ;l4;nZ;iP;l_;mq;ku;iz;m.;nB;lF;e@;fR;aH;dV;ei;cm;f7;d;;eO;X?;[M;]`;Zd;^.;W~;[2;]F;ZJ;SD;TV;RZ;Sm;U$;Ov;S*;T=;RB;PF;LN;JR;Ke;Ii;Gm;J{;L3;J7;KK;L^;GS;BI;C[;A`;D*;B.;CB;?J;BX;9R;7W;9|;8$;98;7=;8P;9c;7g;0a;1s;,i;/w;1/;/3;1Y;/^;0p;$[;%n;)$;%*;)P:~F;%T;(h;$l:yf:zx:x|:z4:v=:z_:xc:ro:ps:r+:p/:qC:rU:pY:r~:mt:q(:i|:h$:i8:jM:hQ:id:gh:el:hz:j2:_x:bD:`H:aZ:__:`q:b):`-:T/:W?:XQ:VU:Wh:Xz:V~:X6:V::O5:PI:NM:Pr:Kh:Nv:P.:N2:OF:PX:FD:GV:EZ:C_:H#:F):G;:HO:FS:?M:;Q:=d:?v:;z:9;:=K:?^:;b:4[:5n:3r:5*:3.:12:4B:5T:3X:+i:,{:+#:,7:-K:+O:(j:+x9|w9~/9}G9~Y9|^9}p:#(9},9u=9vP9tT9ug9vy9t}9t99j#9lK9lt9n-9l19j59mE9nW9dC9bG9dl9d(9e:9fN9dR9]L9ZP9XT9[c9]u9Zy9[I9][9Z`9Xd9SY9Tm9Rq9R-9U;9SA9RW9Jh9Kz9I~9H(9K69LJ9JN9Jw9Au9C-9DA9BE9A[9B+98;99O97S95W98f99x97|98L9/J91o9/s91+9//90C9/Y9%k9%%9#+9)M9%Q9$h9)v8yb8xx8yH8zZ8x_8yq8{)8po8q?8pV8nZ8r{8q#8g}8i58hM8hv8h28f68b@8`D8bi8`m8`)8bO8`S8XN8VR8V{8WK8Vb8LM8Nr8N.8Q=8OB8NX8Fi8G{8F#8HL8FP8DT8Fy8;w8=G8;^8=p8=,84=83T84g85y83}82%86I84N8+L8+u8--8+18,E8+[8)`7}l7}(7}R7{V7|i8#w7}{7ty7r}7uJ7v]7ta7us7w+7u/7ju7mA7lW7m$7k*7l=7e67dN7bR7dw7d47fZ7d_7YJ7^k7[o7[+7[U7YY7Zl7Sf7R|7Q$7SL7Rc7Js7Hx7KD7JZ7H_7K)7JA7C97DM7BQ7@U7Bz7B678H76L77_78q78.76278X70#7.)70O7/f7-j7%v7#z7(F7%]7#a7(,6yT6wX6y}6y96w?6sG6qK6oO6s,6q06o46qZ6i(6g,6iR6hi6fm6bu6`y6``6^d6a.6U06YR6WV6UZ6W=6M(6ON6O36M76GE6F[6D`6I$6G*6E.6Fk6:W6@x6=|6:=6@_6=c6:g66+64/62364Y62^64@6**6,P6)l6.26,66*:5}_5{c6$)5~-5|15uU5sY5u:5s@5uf5sj5m25k65m]5ka5jw5o?5e)5c-5gO5ff5dj5bn5g45e85c=5_F5[b5Yf5Z45YL5UT5SX5Q]5U}5U95S?5QC5Sh5Ql5Hj5K45I85Id5Jv5Hz5C,5A05ER5Bm5@q5AA56?58d56h58J56O50[5.`53$50B5.F5$V5#m5(75$;5%x4wd4z.4x24|U4wK4yp4wt4p*4q=4oB4qg4ok4qM4g74gb4fx4iE4gI4`l4^p4a:4_@4Wc4Ug4V54WI4UM4Wr4Uv4OA4ME4Mn4M*4G64E:4Ee4Fw4D{4GG4EK4=n4:r4;C4:Y44f42j44L42P44u4*a4,C4*G4*p4,(4*-3~93|?3}z3{~3t43sL3uq3su3x;3uW3kC3mh3kl3p33mO3kS3g[3cd3bz3eF3cJ3[m3Yq3ZA3[}3Z%3V/3SK3QO3St3Qx3V@3KB3IF3Mg3Io3I+3KQ3A;3E^3By3@}3AM3;U38p36t3;:37D38V36Z30g3.k33130M3.Q32s3.{3(E3$I3*j3(n3(*3$.2z:2x@2|a2y{2x#2|G2p52qs2ow2t?2iA2gE2kf2gn2l42iP2gT2c]2aa2`w2aG2_K2cm2Wo2Us2Z92VC2W~2Mj2R02OL2MP2Qq2My2J%2GD2EH2Ii2Gm2?92;?2A`2=z2:~2AF23427V24q22u27;25A24X2*D2.e2*m2/32,O2*S2$[1|d2%*2$B1~F1|J2$k1um1sq1x81tB1xc1me1ki1p/1n31op1mt1kx1h$1eB1cF1gg1h61_41]81Z=1__1[y1Y}1V+1R31VU1Sp1Qt1V:1T@1NL1Mc1Kg1Ik1N21C41A81EZ1F)1CE1AI1;Q1;z16p1;617@1;a10d1.h13.13X1*V1(Z1$_1+#1(A1$E1*f0|v0z60x:0|]0tn0t*0p20tT0qo0gZ0k{0lK0if0gj0cr0_60cY0d(0X*0V.0ZP0Zy0Qw0N#0RG0Ob0Mf0R,0J?0GY0E^0I~0B40;*0AL0Au04w02{07C07l0*r0/90*Y0.z0%0/~L/|P/y%/x?/tG/xh/v)/ko/p`/cf/cL/_}/ZC/Vu/Ib/NR/AX/A?/;q/75/3h/$T/,-/+F.xL.p(._H.V?.Mv.;9.8U.30./d-|P-qI-cf-ZC-AX-.w,p2,;N";

    private static final float[] LAND_COS;
    private static final float[] LAND_SIN;
    private static final float[] LAND_LON;
    private static final int DOT_COUNT;
    static {
        int base = ALPH.length();
        int[] lut = new int[128];
        for (int i = 0; i < 128; i++) lut[i] = -1;
        for (int i = 0; i < base; i++) lut[ALPH.charAt(i)] = i;
        DOT_COUNT = BLOB.length() / 3;
        LAND_COS = new float[DOT_COUNT];
        LAND_SIN = new float[DOT_COUNT];
        LAND_LON = new float[DOT_COUNT];
        for (int i = 0; i < DOT_COUNT; i++) {
            int v = lut[BLOB.charAt(i * 3)] * base * base
                  + lut[BLOB.charAt(i * 3 + 1)] * base
                  + lut[BLOB.charAt(i * 3 + 2)];
            double lat = Math.toRadians((v / 720) * 0.5 - 90.0);
            double lon = Math.toRadians((v % 720) * 0.5 - 180.0);
            LAND_COS[i] = (float) Math.cos(lat);
            LAND_SIN[i] = (float) Math.sin(lat);
            LAND_LON[i] = (float) lon;
        }
    }

    private static final float[][] THEMES = {
        {120, 96, 230, 88, 72, 185, 0.085f, 0.58f, 0.50f},  // OFF
        {164, 126, 255, 235, 182, 106, 0.145f, 0.78f, 0.68f}, // WAITING
        {182, 142, 255, 108, 242, 212, 0.36f, 0.96f, 0.85f},  // BUSY
        {102, 242, 196, 158, 122, 255, 0.155f, 1.0f, 0.95f},  // ON
    };

    private static final float TILT = (float) Math.toRadians(17.0);
    private static final float CT = (float) Math.cos(TILT);
    private static final float ST = (float) Math.sin(TILT);

    private final float[] cur = THEMES[0].clone();
    private int mode = MODE_OFF;
    private boolean hasPin;
    private float pinLat, pinLon;
    private String lastPinKey = "";
    private float rot = 0.32f, orbit = 0f, pulse = 0f, spinBoost = 0f;
    private long lastNs = System.nanoTime();
    private final Paint paint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint linePaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Path gridPath = new Path();
    private final Path clipPath = new Path();
    private final ValueAnimator animator;

    GlobeView(Context context) {
        super(context);
        linePaint.setStyle(Paint.Style.STROKE);
        animator = ValueAnimator.ofFloat(0f, 1f);
        animator.setDuration(10000);
        animator.setRepeatCount(ValueAnimator.INFINITE);
        animator.setInterpolator(new LinearInterpolator());
        animator.addUpdateListener(a -> {
            step();
            invalidate();
        });
    }

    void setGlobeState(int newMode, boolean pin, double latDeg, double lonDeg) {
        this.mode = newMode;
        this.hasPin = pin && newMode == MODE_ON;
        if (this.hasPin) {
            this.pinLat = (float) Math.toRadians(latDeg);
            this.pinLon = (float) Math.toRadians(lonDeg);
            String key = ((int) Math.round(latDeg * 10)) + "," + ((int) Math.round(lonDeg * 10));
            if (!key.equals(lastPinKey)) {
                lastPinKey = key;
                float diff = pinLon - rot;
                while (diff > Math.PI) diff -= (float) (Math.PI * 2);
                while (diff < -Math.PI) diff += (float) (Math.PI * 2);
                spinBoost = diff * 0.72f;
            }
        } else {
            lastPinKey = "";
        }
        invalidate();
    }

    void setAnimating(boolean active) {
        if (active) {
            lastNs = System.nanoTime();
            if (!animator.isStarted()) animator.start();
        } else {
            if (animator.isStarted()) animator.cancel();
        }
    }

    @Override protected void onAttachedToWindow() {
        super.onAttachedToWindow();
        setAnimating(true);
    }

    @Override protected void onDetachedFromWindow() {
        setAnimating(false);
        super.onDetachedFromWindow();
    }

    private void step() {
        long now = System.nanoTime();
        float dt = Math.min(0.05f, Math.max(0.001f, (now - lastNs) / 1e9f));
        lastNs = now;
        float[] target = THEMES[Math.max(0, Math.min(3, mode))];
        float k = 1f - (float) Math.exp(-dt * 3.4);
        for (int i = 0; i < cur.length; i++) cur[i] += (target[i] - cur[i]) * k;

        float boostStep = spinBoost * (1f - (float) Math.exp(-dt * 2.4));
        spinBoost -= boostStep;
        rot = (rot + cur[6] * dt + boostStep) % (float) (Math.PI * 2);
        orbit = (orbit + (0.28f + cur[6] * 1.4f) * dt) % (float) (Math.PI * 2);
        pulse = (pulse + dt * 1.15f) % 1f;
    }

    private static int rgba(float r, float g, float b, float a) {
        int ai = Math.max(0, Math.min(255, Math.round(a * 255f)));
        int ri = Math.max(0, Math.min(255, Math.round(r)));
        int gi = Math.max(0, Math.min(255, Math.round(g)));
        int bi = Math.max(0, Math.min(255, Math.round(b)));
        return Color.argb(ai, ri, gi, bi);
    }

    @Override protected void onDraw(Canvas c) {
        int w = getWidth();
        int h = getHeight();
        if (w < 10 || h < 10) return;
        float dp = getResources().getDisplayMetrics().density;

        // Big globe anchored at bottom center so ONLY THE TOP HALF IS VISIBLE
        float R = Math.max(w * 0.66f, h * 0.42f);
        float cx = w * 0.5f;
        float cy = h + R * 0.14f;
        float glow = cur[7];
        float breath = (float) Math.sin(System.currentTimeMillis() * 0.0014) * 0.035f;

        // 1. Subtle drifting starfield in upper sky
        paint.setShader(null);
        paint.setStyle(Paint.Style.FILL);
        double tNow = System.currentTimeMillis() * 0.001;
        for (int i = 0; i < 36; i++) {
            float sx = (float) (((i * 73.137 + tNow * 0.18 * (i % 3 + 1)) % 100.0) / 100.0) * w;
            float sy = (float) (((i * 41.719) % 58.0) / 100.0) * h;
            float dx = sx - cx, dy = sy - cy;
            if (dx * dx + dy * dy < (R + 20 * dp) * (R + 20 * dp)) continue;
            float tw = 0.14f + 0.24f * (0.5f + 0.5f * (float) Math.sin(tNow * 1.3 + i * 0.91));
            paint.setColor(rgba(218, 212, 255, tw));
            c.drawCircle(sx, sy, (0.7f + (i % 3) * 0.35f) * dp, paint);
        }

        // 2. Multi-layered smooth outer atmospheric glow blooming above horizon
        RadialGradient outerGlow = new RadialGradient(cx, cy, R * 1.54f,
            new int[]{
                rgba(cur[0], cur[1], cur[2], 0.34f * glow + breath),
                rgba(cur[3], cur[4], cur[5], 0.19f * glow),
                rgba(cur[3], cur[4], cur[5], 0.05f * glow),
                Color.TRANSPARENT
            },
            new float[]{0.56f, 0.72f, 0.86f, 1.0f},
            Shader.TileMode.CLAMP);
        paint.setShader(outerGlow);
        c.drawRect(0, 0, w, h, paint);

        RadialGradient crestGlow = new RadialGradient(cx, cy - R, R * 0.72f,
            new int[]{
                rgba(cur[0], cur[1], cur[2], 0.28f * glow + breath),
                rgba(cur[3], cur[4], cur[5], 0.08f * glow),
                Color.TRANSPARENT
            },
            new float[]{0f, 0.52f, 1f},
            Shader.TileMode.CLAMP);
        paint.setShader(crestGlow);
        c.drawRect(0, 0, w, h, paint);

        // 3. Clipped sphere interior
        c.save();
        clipPath.reset();
        clipPath.addCircle(cx, cy, R, Path.Direction.CW);
        c.clipPath(clipPath);

        RadialGradient body = new RadialGradient(cx, cy - R * 0.58f, R * 1.05f,
            new int[]{
                0xff1a1d31,
                0xff0f111e,
                rgba(cur[3], cur[4], cur[5], 0.24f * glow),
                rgba(cur[0], cur[1], cur[2], 0.48f * glow)
            },
            new float[]{0f, 0.58f, 0.88f, 1f},
            Shader.TileMode.CLAMP);
        paint.setShader(body);
        c.drawCircle(cx, cy, R, paint);

        // 4. 3D rotating latitude & longitude meridian grid
        linePaint.setStrokeWidth(0.9f * dp);
        for (int deg = -30; deg <= 60; deg += 30) {
            float la = (float) Math.toRadians(deg);
            float cl = (float) Math.cos(la), sl = (float) Math.sin(la);
            gridPath.reset();
            boolean started = false;
            for (int s = 0; s <= 64; s++) {
                float lo = (float) (s * Math.PI * 2.0 / 64.0);
                float x0 = cl * (float) Math.sin(lo);
                float z0 = cl * (float) Math.cos(lo);
                float y1 = sl * CT - z0 * ST;
                float z1 = sl * ST + z0 * CT;
                if (z1 > 0f) {
                    float px = cx + x0 * R;
                    float py = cy - y1 * R;
                    if (!started) { gridPath.moveTo(px, py); started = true; }
                    else gridPath.lineTo(px, py);
                } else {
                    started = false;
                }
            }
            linePaint.setColor(rgba(cur[0], cur[1], cur[2], (deg == 0 ? 0.20f : 0.10f) * glow));
            c.drawPath(gridPath, linePaint);
        }

        for (int m = 0; m < 12; m++) {
            float lo = (float) (m * Math.PI / 6.0) - rot;
            float slo = (float) Math.sin(lo), clo = (float) Math.cos(lo);
            gridPath.reset();
            boolean started = false;
            for (int s = -20; s <= 20; s++) {
                float la = (float) (s * Math.PI * 0.48 / 20.0);
                float cl = (float) Math.cos(la), sl = (float) Math.sin(la);
                float x0 = cl * slo;
                float z0 = cl * clo;
                float y1 = sl * CT - z0 * ST;
                float z1 = sl * ST + z0 * CT;
                if (z1 > 0f) {
                    float px = cx + x0 * R;
                    float py = cy - y1 * R;
                    if (!started) { gridPath.moveTo(px, py); started = true; }
                    else gridPath.lineTo(px, py);
                } else {
                    started = false;
                }
            }
            linePaint.setColor(rgba(cur[0], cur[1], cur[2], 0.11f * glow));
            c.drawPath(gridPath, linePaint);
        }

        // 5. Rotating 3D world landmass dots
        paint.setShader(null);
        float dotScale = Math.max(1.3f * dp, R / 245f);
        float dotAlphaBase = cur[8];
        for (int i = 0; i < DOT_COUNT; i++) {
            float cl = LAND_COS[i];
            float sl = LAND_SIN[i];
            float lo = LAND_LON[i] - rot;
            float x0 = cl * (float) Math.sin(lo);
            float z0 = cl * (float) Math.cos(lo);
            float y1 = sl * CT - z0 * ST;
            float z1 = sl * ST + z0 * CT;
            if (z1 <= 0.02f) continue;
            float py = cy - y1 * R;
            if (py > h + 8 * dp) continue;
            float px = cx + x0 * R;
            float depth = (float) Math.pow(z1, 0.72);
            float alpha = dotAlphaBase * (0.18f + 0.82f * depth);
            float rad = dotScale * (0.68f + 0.76f * depth);
            float r = cur[3] + (cur[0] - cur[3]) * depth + 32f * depth;
            float g = cur[4] + (cur[1] - cur[4]) * depth + 36f * depth;
            float b = cur[5] + (cur[2] - cur[5]) * depth + 24f * depth;
            paint.setColor(rgba(r, g, b, alpha));
            c.drawCircle(px, py, rad, paint);
        }

        // 6. Active VPN target beacon locked onto 3D surface
        if (hasPin) {
            float cl = (float) Math.cos(pinLat), sl = (float) Math.sin(pinLat);
            float lo = pinLon - rot;
            float x0 = cl * (float) Math.sin(lo);
            float z0 = cl * (float) Math.cos(lo);
            float y1 = sl * CT - z0 * ST;
            float z1 = sl * ST + z0 * CT;
            if (z1 > 0.04f) {
                float px = cx + x0 * R;
                float py = cy - y1 * R;
                if (py <= h + 10 * dp) {
                    float vis = Math.min(1f, z1 * 2.2f);
                    linePaint.setStrokeWidth(1.6f * dp);
                    linePaint.setColor(rgba(cur[0], cur[1], cur[2], (1f - pulse) * 0.78f * vis));
                    c.drawCircle(px, py, (6f + pulse * 28f) * dp, linePaint);

                    paint.setShader(new RadialGradient(px, py, 20f * dp,
                        rgba(cur[0], cur[1], cur[2], 0.85f * vis), Color.TRANSPARENT, Shader.TileMode.CLAMP));
                    c.drawCircle(px, py, 20f * dp, paint);
                    paint.setShader(null);
                    paint.setColor(rgba(246, 255, 252, vis));
                    c.drawCircle(px, py, 3.8f * dp, paint);
                }
            }
        }

        // Inner Fresnel horizon edge tint
        RadialGradient innerRim = new RadialGradient(cx, cy, R,
            new int[]{Color.TRANSPARENT, rgba(cur[3], cur[4], cur[5], 0.16f * glow), rgba(cur[0], cur[1], cur[2], 0.56f * glow)},
            new float[]{0.74f, 0.90f, 1.0f}, Shader.TileMode.CLAMP);
        paint.setShader(innerRim);
        c.drawCircle(cx, cy, R, paint);
        c.restore();

        // 7. Smooth glowing horizon rim arc (layered GPU strokes for soft bloom)
        RectF rimBox = new RectF(cx - R, cy - R, cx + R, cy + R);
        linePaint.setStrokeWidth(10f * dp);
        linePaint.setColor(rgba(cur[0], cur[1], cur[2], 0.14f * glow + breath));
        c.drawArc(rimBox, 195f, 150f, false, linePaint);
        linePaint.setStrokeWidth(4.5f * dp);
        linePaint.setColor(rgba(cur[0], cur[1], cur[2], 0.30f * glow + breath));
        c.drawArc(rimBox, 195f, 150f, false, linePaint);
        linePaint.setStrokeWidth(1.8f * dp);
        linePaint.setColor(rgba(cur[0], cur[1], cur[2], 0.78f * glow + breath));
        c.drawArc(rimBox, 195f, 150f, false, linePaint);

        // 8. Traveling orbital spark above the horizon
        float ang = (float) (-Math.PI + (orbit % Math.PI));
        float sx = cx + (float) Math.cos(ang) * R * 1.055f;
        float sy = cy + (float) Math.sin(ang) * R * 1.055f;
        if (sy < h - 6 * dp) {
            paint.setShader(new RadialGradient(sx, sy, 14f * dp,
                new int[]{rgba(245, 250, 255, 0.9f * glow), rgba(cur[0], cur[1], cur[2], 0.45f * glow), Color.TRANSPARENT},
                new float[]{0f, 0.38f, 1f}, Shader.TileMode.CLAMP));
            c.drawCircle(sx, sy, 14f * dp, paint);
        }
    }
}
