package app.meridian.mobile;

import android.animation.ValueAnimator;
import android.content.Context;
import android.graphics.*;
import android.view.HapticFeedbackConstants;
import android.view.MotionEvent;
import android.view.View;
import android.view.animation.LinearInterpolator;

final class PowerOrbView extends View {
    private int mode = GlobeView.MODE_OFF;
    private float phase = 0f;
    private float onBlend = 0f;
    private float pressScale = 1f;
    private long lastNs = System.nanoTime();
    private final Paint fill = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint stroke = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final Paint iconPaint = new Paint(Paint.ANTI_ALIAS_FLAG);
    private final ValueAnimator animator;

    PowerOrbView(Context context) {
        super(context);
        setClickable(true);
        setFocusable(true);
        stroke.setStyle(Paint.Style.STROKE);
        iconPaint.setStyle(Paint.Style.STROKE);
        iconPaint.setStrokeCap(Paint.Cap.ROUND);

        animator = ValueAnimator.ofFloat(0f, 1f);
        animator.setDuration(10000);
        animator.setRepeatCount(ValueAnimator.INFINITE);
        animator.setInterpolator(new LinearInterpolator());
        animator.addUpdateListener(a -> {
            long now = System.nanoTime();
            float dt = Math.min(0.05f, Math.max(0.001f, (now - lastNs) / 1e9f));
            lastNs = now;
            phase = (phase + dt * (mode == GlobeView.MODE_BUSY ? 1.8f : 0.42f)) % 1f;
            float targetOn = mode == GlobeView.MODE_ON ? 1f : 0f;
            onBlend += (targetOn - onBlend) * (1f - (float) Math.exp(-dt * 5.2));
            invalidate();
        });
    }

    void setOrbMode(int newMode) {
        this.mode = newMode;
        setContentDescription(newMode == GlobeView.MODE_OFF
            ? "Turn Meridian on and sync to IP"
            : "Turn Meridian off and return to normal");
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

    @Override public boolean onTouchEvent(MotionEvent event) {
        switch (event.getActionMasked()) {
            case MotionEvent.ACTION_DOWN:
                pressScale = 0.94f;
                invalidate();
                break;
            case MotionEvent.ACTION_UP:
                pressScale = 1f;
                performHapticFeedback(HapticFeedbackConstants.VIRTUAL_KEY);
                invalidate();
                break;
            case MotionEvent.ACTION_CANCEL:
                pressScale = 1f;
                invalidate();
                break;
        }
        return super.onTouchEvent(event);
    }

    private static int lerpColor(int a, int b, float t) {
        int ar = Color.red(a), ag = Color.green(a), ab = Color.blue(a);
        int br = Color.red(b), bg = Color.green(b), bb = Color.blue(b);
        return Color.rgb(
            Math.round(ar + (br - ar) * t),
            Math.round(ag + (bg - ag) * t),
            Math.round(ab + (bb - ab) * t)
        );
    }

    @Override protected void onDraw(Canvas c) {
        float w = getWidth(), h = getHeight();
        float cx = w * 0.5f, cy = h * 0.5f;
        float dp = getResources().getDisplayMetrics().density;
        float orbR = 52f * dp * pressScale;
        float breath = (float) Math.sin(System.currentTimeMillis() * 0.0022) * 0.05f;

        int glowMain = mode == GlobeView.MODE_WAITING ? 0xfff0c982
            : lerpColor(0xff8c6eff, 0xff6cf0c6, onBlend);
        int glowSub = lerpColor(0xff5b42c4, 0xff9a76ff, onBlend);

        // 1. Soft breathing outer aurora aura
        float auraR = orbR * (1.72f + breath);
        fill.setShader(new RadialGradient(cx, cy, auraR,
            new int[]{
                Color.argb(Math.round((88 + 52 * onBlend)), Color.red(glowMain), Color.green(glowMain), Color.blue(glowMain)),
                Color.argb(Math.round((36 + 26 * onBlend)), Color.red(glowSub), Color.green(glowSub), Color.blue(glowSub)),
                Color.TRANSPARENT
            },
            new float[]{0.32f, 0.66f, 1.0f}, Shader.TileMode.CLAMP));
        c.drawCircle(cx, cy, auraR, fill);

        // 2. Smooth expanding concentric ripple waves when ON or WAITING
        if (mode == GlobeView.MODE_ON || mode == GlobeView.MODE_WAITING) {
            for (int k = 0; k < 2; k++) {
                float p = (phase + k * 0.5f) % 1f;
                float r = orbR * (1.02f + p * 0.68f);
                stroke.setStrokeWidth(1.5f * dp);
                stroke.setColor(Color.argb(Math.round((1f - p) * 145),
                    Color.red(glowMain), Color.green(glowMain), Color.blue(glowMain)));
                c.drawCircle(cx, cy, r, stroke);
            }
        }

        // 3. Rotating outer halo ring (fast luminous sweep when BUSY)
        float ringR = orbR + 9f * dp;
        RectF ringRect = new RectF(cx - ringR, cy - ringR, cx + ringR, cy + ringR);
        if (mode == GlobeView.MODE_BUSY) {
            stroke.setStrokeWidth(2.4f * dp);
            stroke.setColor(Color.argb(45, 184, 158, 255));
            c.drawCircle(cx, cy, ringR, stroke);
            stroke.setColor(0xff6cf0c6);
            stroke.setStrokeCap(Paint.Cap.ROUND);
            c.drawArc(ringRect, phase * 360f, 118f, false, stroke);
        } else {
            stroke.setStrokeWidth(1.4f * dp);
            stroke.setColor(Color.argb(Math.round(70 + 115 * onBlend),
                Color.red(glowMain), Color.green(glowMain), Color.blue(glowMain)));
            c.drawCircle(cx, cy, ringR, stroke);
        }

        // 4. Sculpted core orb button
        int topCol = lerpColor(0xff242640, 0xff7ff7cf, onBlend);
        int midCol = lerpColor(0xff141526, 0xff54dcb6, onBlend);
        int botCol = lerpColor(0xff1a1732, 0xff8b7fff, onBlend);
        fill.setShader(new LinearGradient(cx - orbR * 0.6f, cy - orbR, cx + orbR * 0.6f, cy + orbR,
            new int[]{topCol, midCol, botCol}, new float[]{0f, 0.55f, 1f}, Shader.TileMode.CLAMP));
        c.drawCircle(cx, cy, orbR, fill);

        // Specular top glass highlight
        fill.setShader(new RadialGradient(cx - orbR * 0.25f, cy - orbR * 0.35f, orbR * 0.9f,
            Color.argb(Math.round(45 + 65 * onBlend), 255, 255, 255), Color.TRANSPARENT, Shader.TileMode.CLAMP));
        c.drawCircle(cx, cy, orbR, fill);

        // Crisp orb border rim
        stroke.setStrokeWidth(1.4f * dp);
        stroke.setColor(Color.argb(Math.round(95 + 110 * onBlend),
            Color.red(glowMain), Color.green(glowMain), Color.blue(glowMain)));
        c.drawCircle(cx, cy, orbR, stroke);

        // 5. Crisp Power symbol in the center
        int iconColor = lerpColor(0xffe1dcfb, 0xff0a1714, onBlend);
        if (mode == GlobeView.MODE_WAITING) iconColor = 0xfff6ddb0;
        iconPaint.setColor(iconColor);
        iconPaint.setStrokeWidth(3.0f * dp * pressScale);
        float pr = 14.5f * dp * pressScale;
        RectF arc = new RectF(cx - pr, cy - pr, cx + pr, cy + pr);
        c.drawArc(arc, -55f, 290f, false, iconPaint);
        c.drawLine(cx, cy - pr - 2.5f * dp * pressScale, cx, cy - 1.5f * dp * pressScale, iconPaint);
    }
}
