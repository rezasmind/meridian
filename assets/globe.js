(function () {
  if (window.__meridianGlobe) return;
  const ALPH = "#$%()*+,-./0123456789:;=?@ABCDEFGHIJKLMNOPQRSTUVWXYZ[]^_`abcdefghijklmnopqrstuvwxyz{|}~";
  const BASE = ALPH.length;
  const LUT = new Int16Array(128).fill(-1);
  for (let i = 0; i < BASE; i++) LUT[ALPH.charCodeAt(i)] = i;
  const BLOB = "GX_G?TG-LF~JFvZFnkFeiF]yFL.FD@F?4F9=F5FF1NF4]F,mF%cEz]E}kE~}ErmEu{EpqEn1Ej:EmJEfDEa8EbLEeZE`PE[XE]kEPZESiET{EOqES#EMuEKyEH%EK5EF+ELIE?#E@7ECGEAKEDYEB^E39E9WE5`E8nE3dE1hE,^E/lE*bE1#E+uE27E%}D|sE)5E%9E#?E(MD}CDx7D{GDv;DyKDtADz^DuSDxbD{pDvfDq[DlQDrnDmdDkhDr*DlzDp.Dj~Di(DcxDj:De0Dh@DfDDiRD[.D_=DbLD]BD`PDZFD^TDacD[XD_gDbuDTRDWaDRVDXsDVxDQnDX0DS$DMvDQ*DO.DI~DPBDK6DNFDLJDOXDB4DHRDCHDFVDALDGiDB_DEmDH{D=gD7]D?yD8oD;}D?5D8+D;9D@ID1#D43D/)D5GD0;D3KD1OD4^D/SD-WD+[D$QD,nD%dD.$D,*D${D##CyuC})C{-C~;Cy1C|AD#OC}SCxICvMCqCCtQCw`CudCpYCvvCtzCmtChjCo,Cm0Ch$CnDCi8ClHCb2CeBC`6CcFCfTCaJCdXC_NCekC`aCcoCf}C[iCV_C]{CWqC[#C]7CW-CZ=CXBCS6CN,CTJCO@CRNCSaCNVCTsCRwCKqCFgCK-CLACG5CJECC?C=3CACC?GCBUC;KCChC=^CAlC8fC9xC7|C94C4*C5=C8LC1FC,:C/JC0^C+SC,fC/tC(nB}dC$rC*$C(*C)=C%BC(TB}JBx@BvDByRBzeBuZBxiBy{BpyBr1Bm%Bn9BqIBr[BmQBp`BiYBdOBg^BebBhpBj)BdyBh-Ba%B_+Bb9B]/B`?BaQB[GB]YB`hBXbBSWBVfBWxBW4BXHBS=BN2BL6BOFBMJBPXBKNBN]BOoBJeBMsBKwBFmBH#BBuBF)BG;BEABHOBCFBFTB?NB8DB;RB9VB=eB?wB8mB;{B?3B;7B0}B41B5EB09B3IB1MB4[B2`B5nB0dB3rB,lB%bB*pB(tB,(B-:B(0B+@B,RAzBA}PA~cAyXA|gB#uAzkA}yB#2Az(A}6Av0At4Ar8AuHAvZAqPAt_AuqAk]AnkAiaAloAn%AhwAl+Aj/Am?AnQAiGAlUAeOAcSAaWAdfAexA`nAc|Ab$Ae4A^.AW~A[2A]FAW:AZKAXOA[^A]pAWfAZtASnAQrAU$AOvAS*AT=AO2ARBAPFASTATgAGDAJRAKeAIiAGmAJ{AL3AG)AJ7AKKADEA?9ABIAC[A=QAA`A?dABrAD*A=zAB.A9)A7-A51A8AA9SA4IA7WA5[A8jA9|A,YA/hA0zA.~A-(A06A1JA,@A/NA0aA$LA)Z@~PA%_A(q@}gA$u@~yA(-A)A@~5A%E@z?@xC@vG@yU@zi@u_@xm@z#@{7@mo@r5@m+@p9@n?@qM@r`@mU@qv@gb@ef@ht@j,@d|@h0@iD@jV@eL@im@_X@]]@`k@a}@[s@a9@bM@]D@`R@XL@SB@VP@TT@Wc@Xu@Sk@X1@V5@YE@T9@O/@PC@K7@NG@OY@Pl@Kb@Np@P(@N,@Cr@G$@H8@C.@GP@ET@CX@Fg@Gy@Bo@E}@=w@@0@9$@?H@9P@=_@?q@8g@3]@4o@2s@0w@4+@5?@03@3C@1G@4U@5h@(E@,f@-x@(n@+|@-4@(*@+8@,L@#F?z:?~]?zf?}t@#,?y|?}0?~D?t.?r2?uB?vT?qJ?uk?v}?qs?u%?v9?j)?m7?nK?iA?mb?kf?ij?n0?e.?fB?a6?dF?eY?ab?dp?f(?`x?Zn?]$?^8?X.?[=?]P?XX?[g?]y?Wo?Re?Sw?Q{?P#?TG?O;?S^?Tp?Of?J[?Kn?Gv?K*?L??G3?KU?IY?G^?Cf?B|?D4??*?B8?CL?D_??T?9]?4R?8s?4{?8/?9C?7G?5K?8Y?1S?,I?/W?0j?.n?,s?19?0Q?)K=~A?%O?(b?$f?)t=~j?)0=~$?(H=v6=yF=zX=x]=yo={%=uw=z?=xC={Q=n-=rO=mE=qf=mo=p}=r5=p9=n?=jG=e;=i^=gb=ef=j,=iD=b==]2=aT=_X=]]=a}=[s=a9=T)=W7=XK=VP=Wc=Xu=Sk=X1=V5=YE=K{=PC=OY=Pl=Kb=Np=P(=N,=L0=H8=C.=GP=ET=CX=Fg=Gy=E}=G5=@/=9#=?H=;L=9P=?q=;u=?-=95=4+=5?=3C=5h=0^=4~=3(=1,=4:=-4=+8=,L=-_=(T=,u=*y=(}=-F;}0;~D;|H;zL;}Z;~m;|q;~)=#;;z1;}A;v9;t?;rC;vd;th;uz;r(;u6;vJ;l4;nZ;iP;l_;mq;ku;iz;m.;nB;lF;e@;fR;aH;dV;ei;cm;f7;d;;eO;X?;[M;]`;Zd;^.;W~;[2;]F;ZJ;SD;TV;RZ;Sm;U$;Ov;S*;T=;RB;PF;LN;JR;Ke;Ii;Gm;J{;L3;J7;KK;L^;GS;BI;C[;A`;D*;B.;CB;?J;BX;9R;7W;9|;8$;98;7=;8P;9c;7g;0a;1s;,i;/w;1/;/3;1Y;/^;0p;$[;%n;)$;%*;)P:~F;%T;(h;$l:yf:zx:x|:z4:v=:z_:xc:ro:ps:r+:p/:qC:rU:pY:r~:mt:q(:i|:h$:i8:jM:hQ:id:gh:el:hz:j2:_x:bD:`H:aZ:__:`q:b):`-:T/:W?:XQ:VU:Wh:Xz:V~:X6:V::O5:PI:NM:Pr:Kh:Nv:P.:N2:OF:PX:FD:GV:EZ:C_:H#:F):G;:HO:FS:?M:;Q:=d:?v:;z:9;:=K:?^:;b:4[:5n:3r:5*:3.:12:4B:5T:3X:+i:,{:+#:,7:-K:+O:(j:+x9|w9~/9}G9~Y9|^9}p:#(9},9u=9vP9tT9ug9vy9t}9t99j#9lK9lt9n-9l19j59mE9nW9dC9bG9dl9d(9e:9fN9dR9]L9ZP9XT9[c9]u9Zy9[I9][9Z`9Xd9SY9Tm9Rq9R-9U;9SA9RW9Jh9Kz9I~9H(9K69LJ9JN9Jw9Au9C-9DA9BE9A[9B+98;99O97S95W98f99x97|98L9/J91o9/s91+9//90C9/Y9%k9%%9#+9)M9%Q9$h9)v8yb8xx8yH8zZ8x_8yq8{)8po8q?8pV8nZ8r{8q#8g}8i58hM8hv8h28f68b@8`D8bi8`m8`)8bO8`S8XN8VR8V{8WK8Vb8LM8Nr8N.8Q=8OB8NX8Fi8G{8F#8HL8FP8DT8Fy8;w8=G8;^8=p8=,84=83T84g85y83}82%86I84N8+L8+u8--8+18,E8+[8)`7}l7}(7}R7{V7|i8#w7}{7ty7r}7uJ7v]7ta7us7w+7u/7ju7mA7lW7m$7k*7l=7e67dN7bR7dw7d47fZ7d_7YJ7^k7[o7[+7[U7YY7Zl7Sf7R|7Q$7SL7Rc7Js7Hx7KD7JZ7H_7K)7JA7C97DM7BQ7@U7Bz7B678H76L77_78q78.76278X70#7.)70O7/f7-j7%v7#z7(F7%]7#a7(,6yT6wX6y}6y96w?6sG6qK6oO6s,6q06o46qZ6i(6g,6iR6hi6fm6bu6`y6``6^d6a.6U06YR6WV6UZ6W=6M(6ON6O36M76GE6F[6D`6I$6G*6E.6Fk6:W6@x6=|6:=6@_6=c6:g66+64/62364Y62^64@6**6,P6)l6.26,66*:5}_5{c6$)5~-5|15uU5sY5u:5s@5uf5sj5m25k65m]5ka5jw5o?5e)5c-5gO5ff5dj5bn5g45e85c=5_F5[b5Yf5Z45YL5UT5SX5Q]5U}5U95S?5QC5Sh5Ql5Hj5K45I85Id5Jv5Hz5C,5A05ER5Bm5@q5AA56?58d56h58J56O50[5.`53$50B5.F5$V5#m5(75$;5%x4wd4z.4x24|U4wK4yp4wt4p*4q=4oB4qg4ok4qM4g74gb4fx4iE4gI4`l4^p4a:4_@4Wc4Ug4V54WI4UM4Wr4Uv4OA4ME4Mn4M*4G64E:4Ee4Fw4D{4GG4EK4=n4:r4;C4:Y44f42j44L42P44u4*a4,C4*G4*p4,(4*-3~93|?3}z3{~3t43sL3uq3su3x;3uW3kC3mh3kl3p33mO3kS3g[3cd3bz3eF3cJ3[m3Yq3ZA3[}3Z%3V/3SK3QO3St3Qx3V@3KB3IF3Mg3Io3I+3KQ3A;3E^3By3@}3AM3;U38p36t3;:37D38V36Z30g3.k33130M3.Q32s3.{3(E3$I3*j3(n3(*3$.2z:2x@2|a2y{2x#2|G2p52qs2ow2t?2iA2gE2kf2gn2l42iP2gT2c]2aa2`w2aG2_K2cm2Wo2Us2Z92VC2W~2Mj2R02OL2MP2Qq2My2J%2GD2EH2Ii2Gm2?92;?2A`2=z2:~2AF23427V24q22u27;25A24X2*D2.e2*m2/32,O2*S2$[1|d2%*2$B1~F1|J2$k1um1sq1x81tB1xc1me1ki1p/1n31op1mt1kx1h$1eB1cF1gg1h61_41]81Z=1__1[y1Y}1V+1R31VU1Sp1Qt1V:1T@1NL1Mc1Kg1Ik1N21C41A81EZ1F)1CE1AI1;Q1;z16p1;617@1;a10d1.h13.13X1*V1(Z1$_1+#1(A1$E1*f0|v0z60x:0|]0tn0t*0p20tT0qo0gZ0k{0lK0if0gj0cr0_60cY0d(0X*0V.0ZP0Zy0Qw0N#0RG0Ob0Mf0R,0J?0GY0E^0I~0B40;*0AL0Au04w02{07C07l0*r0/90*Y0.z0%0/~L/|P/y%/x?/tG/xh/v)/ko/p`/cf/cL/_}/ZC/Vu/Ib/NR/AX/A?/;q/75/3h/$T/,-/+F.xL.p(._H.V?.Mv.;9.8U.30./d-|P-qI-cf-ZC-AX-.w,p2,;N";

  const count = (BLOB.length / 3) | 0;
  const landCosLat = new Float32Array(count);
  const landSinLat = new Float32Array(count);
  const landLon = new Float32Array(count);
  const D2R = Math.PI / 180;
  for (let i = 0; i < count; i++) {
    const v = LUT[BLOB.charCodeAt(i * 3)] * BASE * BASE
      + LUT[BLOB.charCodeAt(i * 3 + 1)] * BASE
      + LUT[BLOB.charCodeAt(i * 3 + 2)];
    const lat = (((v / 720) | 0) * 0.5 - 90) * D2R;
    const lon = ((v % 720) * 0.5 - 180) * D2R;
    landCosLat[i] = Math.cos(lat);
    landSinLat[i] = Math.sin(lat);
    landLon[i] = lon;
  }

  // Soft starfield particles
  const stars = Array.from({ length: 46 }, (_, i) => ({
    x: ((i * 73.137) % 100) / 100,
    y: ((i * 41.719) % 62) / 100,
    r: 0.65 + (i % 4) * 0.32,
    p: i * 0.91,
  }));

  const THEMES = {
    off:     { r1: 120, g1: 96,  b1: 230, r2: 88,  g2: 72,  b2: 185, speed: 0.085, glow: 0.56, dotA: 0.48 },
    waiting: { r1: 164, g1: 126, b1: 255, r2: 235, g2: 182, b2: 106, speed: 0.145, glow: 0.78, dotA: 0.68 },
    busy:    { r1: 182, g1: 142, b1: 255, r2: 108, g2: 242, b2: 212, speed: 0.36,  glow: 0.96, dotA: 0.85 },
    on:      { r1: 102, g1: 242, b1: 196, r2: 158, g2: 122, b2: 255, speed: 0.155, glow: 1.0,  dotA: 0.94 },
  };

  let cur = { ...THEMES.off };
  let rot = 0.28;
  let orbit = 0;
  let pulse = 0;
  let lastT = performance.now();
  let lastTargetKey = "";
  let spinBoost = 0;
  const TILT = 17 * D2R;
  const CT = Math.cos(TILT);
  const ST = Math.sin(TILT);
  const reduced = window.matchMedia && window.matchMedia("(prefers-reduced-motion: reduce)").matches;

  function lerp(a, b, t) { return a + (b - a) * t; }

  function draw(now) {
    requestAnimationFrame(draw);
    if (document.hidden) { lastT = now; return; }
    const canvas = document.getElementById("meridian-globe");
    if (!canvas) { lastT = now; return; }
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const dt = Math.min(0.05, Math.max(0.001, (now - lastT) / 1000));
    lastT = now;

    const dpr = Math.min(window.devicePixelRatio || 1, 2);
    const w = canvas.clientWidth;
    const h = canvas.clientHeight;
    if (w < 10 || h < 10) return;
    const pw = Math.round(w * dpr);
    const ph = Math.round(h * dpr);
    if (canvas.width !== pw || canvas.height !== ph) {
      canvas.width = pw;
      canvas.height = ph;
    }

    const mode = canvas.dataset.mode || "off";
    const target = THEMES[mode] || THEMES.off;
    const k = 1 - Math.exp(-dt * 3.4);
    for (const key in cur) cur[key] = lerp(cur[key], target[key], k);

    const hasPin = canvas.dataset.lat !== "" && canvas.dataset.lon !== "" && mode === "on";
    const pinLat = hasPin ? parseFloat(canvas.dataset.lat) * D2R : 0;
    const pinLon = hasPin ? parseFloat(canvas.dataset.lon) * D2R : 0;
    const targetKey = hasPin ? canvas.dataset.lat + "," + canvas.dataset.lon : "";
    if (hasPin && targetKey !== lastTargetKey) {
      lastTargetKey = targetKey;
      // Gently align target longitude toward front hemisphere when newly connected
      let diff = pinLon - rot;
      while (diff > Math.PI) diff -= Math.PI * 2;
      while (diff < -Math.PI) diff += Math.PI * 2;
      spinBoost = diff * 0.72;
    } else if (!hasPin) {
      lastTargetKey = "";
    }

    if (!reduced) {
      const boostStep = spinBoost * (1 - Math.exp(-dt * 2.4));
      spinBoost -= boostStep;
      rot = (rot + cur.speed * dt + boostStep) % (Math.PI * 2);
      orbit = (orbit + (0.28 + cur.speed * 1.4) * dt) % (Math.PI * 2);
      pulse = (pulse + dt * 1.15) % 1;
    }

    ctx.save();
    ctx.scale(dpr, dpr);
    ctx.clearRect(0, 0, w, h);

    // Big globe anchored at bottom so ONLY TOP HALF is visible
    const R = Math.min(Math.max(w * 0.55, h * 0.55), 560);
    const cx = w * 0.5;
    const cy = h + R * 0.42;
    const breath = reduced ? 0 : Math.sin(now * 0.0014) * 0.04;

    const c1 = `${cur.r1 | 0},${cur.g1 | 0},${cur.b1 | 0}`;
    const c2 = `${cur.r2 | 0},${cur.g2 | 0},${cur.b2 | 0}`;

    // 1. Subtle drifting starfield in upper dark space
    for (let i = 0; i < stars.length; i++) {
      const s = stars[i];
      const sx = ((s.x + (reduced ? 0 : now * 0.000003 * (i % 3 + 1))) % 1) * w;
      const sy = s.y * h;
      const dx = sx - cx, dy = sy - cy;
      if (dx * dx + dy * dy < (R + 18) * (R + 18)) continue;
      const tw = 0.14 + 0.24 * (0.5 + 0.5 * Math.sin(now * 0.0013 + s.p));
      ctx.fillStyle = `rgba(218,212,255,${tw.toFixed(3)})`;
      ctx.beginPath();
      ctx.arc(sx, sy, s.r, 0, Math.PI * 2);
      ctx.fill();
    }

    // 2. Smooth multi-layered atmospheric outer glow blooming behind top arc
    const gOuter = ctx.createRadialGradient(cx, cy, R * 0.84, cx, cy, R * 1.56);
    gOuter.addColorStop(0.0, `rgba(${c1},${(0.32 * cur.glow + breath).toFixed(3)})`);
    gOuter.addColorStop(0.28, `rgba(${c2},${(0.18 * cur.glow + breath * 0.5).toFixed(3)})`);
    gOuter.addColorStop(0.62, `rgba(${c2},${(0.05 * cur.glow).toFixed(3)})`);
    gOuter.addColorStop(1.0, "rgba(9,10,16,0)");
    ctx.fillStyle = gOuter;
    ctx.fillRect(0, 0, w, h);

    // Extra soft crest spotlight right behind the top horizon
    const gCrest = ctx.createRadialGradient(cx, cy - R, 0, cx, cy - R, R * 0.72);
    gCrest.addColorStop(0.0, `rgba(${c1},${(0.26 * cur.glow + breath).toFixed(3)})`);
    gCrest.addColorStop(0.5, `rgba(${c2},${(0.08 * cur.glow).toFixed(3)})`);
    gCrest.addColorStop(1.0, "rgba(9,10,16,0)");
    ctx.fillStyle = gCrest;
    ctx.fillRect(0, 0, w, h);

    // 3. Subtle outer orbital ring (back pass)
    ctx.save();
    ctx.translate(cx, cy);
    ctx.rotate(-0.14);
    ctx.strokeStyle = `rgba(${c1},${(0.16 * cur.glow).toFixed(3)})`;
    ctx.lineWidth = 1.1;
    ctx.beginPath();
    ctx.ellipse(0, 0, R * 1.11, R * 0.36, 0, Math.PI, Math.PI * 2);
    ctx.stroke();
    ctx.restore();

    // 4. Sphere base body with smooth deep-space shading
    ctx.save();
    ctx.beginPath();
    ctx.arc(cx, cy, R, 0, Math.PI * 2);
    ctx.clip();

    const bodyGrad = ctx.createRadialGradient(cx, cy - R * 0.62, R * 0.08, cx, cy, R);
    bodyGrad.addColorStop(0.0, "#191c2e");
    bodyGrad.addColorStop(0.58, "#10121f");
    bodyGrad.addColorStop(0.90, `rgba(${c2},0.22)`);
    bodyGrad.addColorStop(1.0, `rgba(${c1},0.46)`);
    ctx.fillStyle = bodyGrad;
    ctx.fillRect(cx - R, cy - R, R * 2, R * 2);

    // 5. Rotating 3D meridian longitude arcs + latitude parallels
    ctx.lineWidth = 0.85;
    // Latitude parallels (-30, 0, 30, 60)
    for (let deg = -30; deg <= 60; deg += 30) {
      const la = deg * D2R;
      const cl = Math.cos(la), sl = Math.sin(la);
      ctx.beginPath();
      let started = false;
      for (let s = 0; s <= 72; s++) {
        const lo = (s / 72) * Math.PI * 2;
        const x0 = cl * Math.sin(lo);
        const y0 = sl;
        const z0 = cl * Math.cos(lo);
        const y1 = y0 * CT - z0 * ST;
        const z1 = y0 * ST + z0 * CT;
        if (z1 > 0) {
          const px = cx + x0 * R;
          const py = cy - y1 * R;
          if (!started) { ctx.moveTo(px, py); started = true; }
          else ctx.lineTo(px, py);
        } else {
          started = false;
        }
      }
      ctx.strokeStyle = deg === 0
        ? `rgba(${c1},${(0.20 * cur.glow).toFixed(3)})`
        : `rgba(${c1},${(0.095 * cur.glow).toFixed(3)})`;
      ctx.stroke();
    }

    // Longitude meridians rotating continuously every 30 deg
    for (let m = 0; m < 12; m++) {
      const lo = (m * Math.PI) / 6 - rot;
      const slo = Math.sin(lo), clo = Math.cos(lo);
      ctx.beginPath();
      let started = false;
      for (let s = -24; s <= 24; s++) {
        const la = (s / 24) * (Math.PI * 0.48);
        const cl = Math.cos(la), sl = Math.sin(la);
        const x0 = cl * slo;
        const y0 = sl;
        const z0 = cl * clo;
        const y1 = y0 * CT - z0 * ST;
        const z1 = y0 * ST + z0 * CT;
        if (z1 > 0) {
          const px = cx + x0 * R;
          const py = cy - y1 * R;
          if (!started) { ctx.moveTo(px, py); started = true; }
          else ctx.lineTo(px, py);
        } else {
          started = false;
        }
      }
      ctx.strokeStyle = `rgba(${c1},${(0.11 * cur.glow).toFixed(3)})`;
      ctx.stroke();
    }

    // 6. 3D rotating world landmass dots with smooth limb darkening & atmospheric tint
    const dotScale = Math.max(1.55, R / 255);
    for (let i = 0; i < count; i++) {
      const cl = landCosLat[i];
      const sl = landSinLat[i];
      const lo = landLon[i] - rot;
      const x0 = cl * Math.sin(lo);
      const y0 = sl;
      const z0 = cl * Math.cos(lo);
      const y1 = y0 * CT - z0 * ST;
      const z1 = y0 * ST + z0 * CT;
      if (z1 <= 0.02) continue;
      const py = cy - y1 * R;
      if (py > h + 6) continue;
      const px = cx + x0 * R;
      const depth = Math.pow(z1, 0.72);
      const alpha = cur.dotA * (0.16 + 0.84 * depth);
      const rad = dotScale * (0.72 + 0.78 * depth);
      // Blend from rim accent toward bright core
      const r = (cur.r2 + (cur.r1 - cur.r2) * depth + 32 * depth) | 0;
      const g = (cur.g2 + (cur.g1 - cur.g2) * depth + 36 * depth) | 0;
      const b = (cur.b2 + (cur.b1 - cur.b2) * depth + 24 * depth) | 0;
      ctx.fillStyle = `rgba(${Math.min(255, r)},${Math.min(255, g)},${Math.min(255, b)},${alpha.toFixed(3)})`;
      ctx.beginPath();
      ctx.arc(px, py, rad, 0, Math.PI * 2);
      ctx.fill();
    }

    // 7. Active VPN target beacon locked onto the rotating 3D sphere
    if (hasPin) {
      const cl = Math.cos(pinLat), sl = Math.sin(pinLat);
      const lo = pinLon - rot;
      const x0 = cl * Math.sin(lo);
      const y0 = sl;
      const z0 = cl * Math.cos(lo);
      const y1 = y0 * CT - z0 * ST;
      const z1 = y0 * ST + z0 * CT;
      if (z1 > 0.04) {
        const px = cx + x0 * R;
        const py = cy - y1 * R;
        if (py <= h + 10) {
          const vis = Math.min(1, z1 * 2.2);
          // Expanding beacon halo
          const ringR = 6 + pulse * 30;
          ctx.strokeStyle = `rgba(${c1},${((1 - pulse) * 0.75 * vis).toFixed(3)})`;
          ctx.lineWidth = 1.6;
          ctx.beginPath();
          ctx.arc(px, py, ringR, 0, Math.PI * 2);
          ctx.stroke();

          // Glow pool
          const bg = ctx.createRadialGradient(px, py, 0, px, py, 22);
          bg.addColorStop(0, `rgba(${c1},${(0.85 * vis).toFixed(3)})`);
          bg.addColorStop(1, `rgba(${c1},0)`);
          ctx.fillStyle = bg;
          ctx.beginPath();
          ctx.arc(px, py, 22, 0, Math.PI * 2);
          ctx.fill();

          // Bright core pin
          ctx.fillStyle = `rgba(246,255,252,${vis.toFixed(3)})`;
          ctx.beginPath();
          ctx.arc(px, py, 3.8, 0, Math.PI * 2);
          ctx.fill();
        }
      }
    }

    // Inner Fresnel atmosphere rim shading inside sphere edge
    const innerRim = ctx.createRadialGradient(cx, cy, R * 0.76, cx, cy, R);
    innerRim.addColorStop(0, "rgba(0,0,0,0)");
    innerRim.addColorStop(0.75, `rgba(${c2},${(0.14 * cur.glow).toFixed(3)})`);
    innerRim.addColorStop(1.0, `rgba(${c1},${(0.54 * cur.glow).toFixed(3)})`);
    ctx.fillStyle = innerRim;
    ctx.fillRect(cx - R, cy - R, R * 2, R * 2);
    ctx.restore();

    // 8. Crisp luminous horizon rim arc along the upper silhouette
    ctx.save();
    ctx.beginPath();
    ctx.arc(cx, cy, R, Math.PI * 1.05, Math.PI * 1.95);
    ctx.strokeStyle = `rgba(${c1},${(0.68 * cur.glow + breath).toFixed(3)})`;
    ctx.lineWidth = 2.0;
    ctx.shadowColor = `rgba(${c1},0.95)`;
    ctx.shadowBlur = 18;
    ctx.stroke();
    ctx.restore();

    // 9. Traveling satellite spark on orbiting track (upper arc only)
    const ang = -Math.PI + (orbit % Math.PI);
    const ox = Math.cos(ang) * R * 1.055;
    const oy = Math.sin(ang) * R * 1.055;
    const sx = cx + ox;
    const sy = cy + oy;
    if (sy < h - 8) {
      const sg = ctx.createRadialGradient(sx, sy, 0, sx, sy, 14);
      sg.addColorStop(0, `rgba(245,250,255,${(0.9 * cur.glow).toFixed(3)})`);
      sg.addColorStop(0.35, `rgba(${c1},${(0.55 * cur.glow).toFixed(3)})`);
      sg.addColorStop(1, `rgba(${c1},0)`);
      ctx.fillStyle = sg;
      ctx.beginPath();
      ctx.arc(sx, sy, 14, 0, Math.PI * 2);
      ctx.fill();
    }

    ctx.restore();
  }

  window.__meridianGlobe = true;
  requestAnimationFrame(draw);
})();
