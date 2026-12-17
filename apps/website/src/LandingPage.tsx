import { useEffect, useRef } from "react";

const TEXT = "DADL";
const COLORS = ["#F3F2EE", "#7CC2F5", "#0C8CE9", "#9747FF", "#FFD66B"];

interface Particle {
  x: number;
  y: number;
  vx: number;
  vy: number;
  hx: number;
  hy: number;
}

interface Ring {
  x: number;
  y: number;
  t: number;
}

export function LandingPage() {
  const stageRef = useRef<HTMLElement>(null);
  const canvasRef = useRef<HTMLCanvasElement>(null);
  const wordRef = useRef<HTMLHeadingElement>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    const word = wordRef.current;
    const stage = stageRef.current;
    if (!canvas || !word || !stage) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) {
      // Keep the plain HTML wordmark visible when canvas is unavailable.
      return;
    }
    const reducedMotion =
      typeof window.matchMedia === "function" &&
      window.matchMedia("(prefers-reduced-motion: reduce)").matches;
    const previousOverflow = document.body.style.overflow;
    document.body.style.overflow = "hidden";

    let particles: Particle[] = [];
    let rings: Ring[] = [];
    let W = 0;
    let H = 0;
    let dpr = 1;
    let box = { x: 0, y: 0, w: 0, h: 0 };
    let step = 3;
    let dot = 2;
    let pointerX = -1e4;
    let pointerY = -1e4;
    let pointerTime = -1e4;
    const startTime = performance.now();
    let visible = false;
    let raf = 0;
    let disposed = false;

    const draw = (now: number) => {
      ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
      ctx.clearRect(0, 0, W, H);
      const buckets: Particle[][] = [[], [], [], [], []];
      for (const p of particles) {
        const speed = Math.abs(p.vx) + Math.abs(p.vy);
        const bucket =
          speed < 0.5 ? 0 : speed < 2 ? 1 : speed < 6 ? 2 : speed < 14 ? 3 : 4;
        buckets[bucket].push(p);
      }
      ctx.fillStyle = COLORS[0];
      for (const p of buckets[0]) ctx.fillRect(p.x, p.y, dot, dot);
      ctx.lineCap = "round";
      ctx.lineWidth = dot;
      for (let bucket = 1; bucket < 5; bucket += 1) {
        ctx.strokeStyle = COLORS[bucket];
        ctx.beginPath();
        for (const p of buckets[bucket]) {
          ctx.moveTo(p.x - 1.6 * p.vx, p.y - 1.6 * p.vy);
          ctx.lineTo(p.x, p.y);
        }
        ctx.stroke();
      }
      rings = rings.filter((ring) => now - ring.t < 700);
      for (const ring of rings) {
        const k = (now - ring.t) / 700;
        ctx.strokeStyle = `rgba(12,140,233,${(1 - k).toFixed(3)})`;
        ctx.lineWidth = 2 + 6 * (1 - k);
        ctx.beginPath();
        ctx.arc(ring.x, ring.y, 20 + 520 * k, 0, Math.PI * 2);
        ctx.stroke();
      }
    };

    const resize = () => {
      const rect = canvas.getBoundingClientRect();
      const wordRect = word.getBoundingClientRect();
      if (!rect.width || !rect.height || !wordRect.width || !wordRect.height) {
        return;
      }
      dpr = Math.min(2, window.devicePixelRatio || 1);
      W = rect.width;
      H = rect.height;
      canvas.width = Math.round(W * dpr);
      canvas.height = Math.round(H * dpr);
      box = {
        x: wordRect.left - rect.left - 48,
        y: wordRect.top - rect.top - 40,
        w: wordRect.width + 96,
        h: wordRect.height + 40,
      };
      const off = document.createElement("canvas");
      off.width = Math.ceil(box.w);
      off.height = Math.ceil(box.h);
      const octx = off.getContext("2d");
      if (!octx) return;
      const cs = getComputedStyle(word);
      octx.font = `${cs.fontWeight} ${cs.fontSize} ${cs.fontFamily}`;
      if ("letterSpacing" in octx) {
        octx.letterSpacing = cs.letterSpacing;
      }
      const metrics = octx.measureText(TEXT);
      const baseline =
        40 +
        (wordRect.height +
          metrics.actualBoundingBoxAscent -
          metrics.actualBoundingBoxDescent) /
          2;
      const inkShift =
        (metrics.actualBoundingBoxRight - metrics.actualBoundingBoxLeft) / 2;
      const centerX = 48 + wordRect.width / 2;
      octx.fillStyle = "#fff";
      octx.fillText(TEXT, centerX - inkShift, baseline);
      const data = octx.getImageData(0, 0, off.width, off.height).data;
      step = Math.max(3, Math.round(box.w / 330));
      const previous = particles;
      particles = [];
      for (let y = 0; y < off.height; y += step) {
        for (let x = 0; x < off.width; x += step) {
          if (data[(y * off.width + x) * 4 + 3] < 128) continue;
          const hx = box.x + x;
          const hy = box.y + y;
          const particle =
            previous[particles.length] ??
            ({ x: hx, y: hy, vx: 0, vy: 0, hx: 0, hy: 0 } satisfies Particle);
          particle.hx = hx;
          particle.hy = hy;
          particles.push(particle);
        }
      }
      dot = Math.max(1.6, 0.6 * step);
      word.classList.add("is-drawn");
      if (reducedMotion || !visible) {
        for (const p of particles) {
          p.x = p.hx;
          p.y = p.hy;
          p.vx = 0;
          p.vy = 0;
        }
        draw(performance.now());
      }
    };

    const scatter = () => {
      const cx = box.x + box.w / 2;
      const cy = box.y + box.h / 2;
      for (const p of particles) {
        const a = Math.random() * Math.PI * 2;
        const r = 120 + Math.random() * box.w * 0.7;
        p.x = cx + Math.cos(a) * r;
        p.y = cy + Math.sin(a) * r * 0.45;
        p.vx = -16 * Math.sin(a);
        p.vy = 8 * Math.cos(a);
      }
    };

    const tick = (now: number) => {
      raf = requestAnimationFrame(tick);
      const t = now - startTime;
      let ax = pointerX;
      let ay = pointerY;
      if (now - pointerTime > 2200) {
        ax = box.x + box.w * (0.5 + 0.44 * Math.sin(t / 1500));
        ay = box.y + box.h * (0.5 + 0.32 * Math.sin(t / 610));
      }
      const radius = Math.max(90, box.w / 11);
      const radius2 = radius * radius;
      for (const p of particles) {
        const dx = p.x - ax;
        const dy = p.y - ay;
        const d2 = dx * dx + dy * dy;
        if (d2 < radius2) {
          const d = Math.sqrt(d2) || 1;
          const f = (1 - d / radius) * 3.4;
          p.vx += (dx / d) * f - (dy / d) * f * 0.6;
          p.vy += (dy / d) * f + (dx / d) * f * 0.6;
        }
        const targetY = p.hy + 1.6 * Math.sin(t / 650 + p.hx / 55);
        p.vx = (p.vx + (p.hx - p.x) * 0.032) * 0.87;
        p.vy = (p.vy + (targetY - p.y) * 0.032) * 0.87;
        p.x += p.vx;
        p.y += p.vy;
      }
      draw(now);
    };

    const toLocal = (event: MouseEvent): [number, number] => {
      const rect = canvas.getBoundingClientRect();
      return [event.clientX - rect.left, event.clientY - rect.top];
    };
    const onMove = (event: MouseEvent) => {
      [pointerX, pointerY] = toLocal(event);
      pointerTime = performance.now();
    };
    const onLeave = () => {
      pointerX = pointerY = -1e4;
      pointerTime = performance.now() - 1600;
    };
    const onClick = (event: MouseEvent) => {
      if ((event.target as Element | null)?.closest("a")) return;
      const [cx, cy] = toLocal(event);
      const now = performance.now();
      for (const p of particles) {
        const dx = p.x - cx;
        const dy = p.y - cy;
        const d = Math.sqrt(dx * dx + dy * dy) || 1;
        const force = 44 * Math.max(0.12, 1 - d / 760) * (0.5 + Math.random());
        p.vx += (dx / d) * force;
        p.vy += (dy / d) * force - 6 * Math.random();
      }
      rings.push({ x: cx, y: cy, t: now });
      pointerTime = now;
    };

    let io: IntersectionObserver | null = null;
    let ro: ResizeObserver | null = null;
    if (typeof IntersectionObserver !== "undefined") {
      io = new IntersectionObserver(
        (entries) => {
          for (const entry of entries) {
            if (entry.isIntersecting && !visible) {
              visible = true;
              if (!reducedMotion) {
                scatter();
                cancelAnimationFrame(raf);
                raf = requestAnimationFrame(tick);
              }
            } else if (!entry.isIntersecting && visible) {
              visible = false;
              cancelAnimationFrame(raf);
            }
          }
        },
        { threshold: 0.2 },
      );
    }
    if (typeof ResizeObserver !== "undefined") {
      ro = new ResizeObserver(() => resize());
    }
    const onResize = () => resize();
    window.addEventListener("resize", onResize);

    const fontReady = document.fonts?.ready ?? Promise.resolve();
    fontReady.then(() => {
      if (disposed) return;
      resize();
      if (io) io.observe(canvas);
      if (ro) ro.observe(canvas);
    });

    if (!reducedMotion) {
      stage.addEventListener("mousemove", onMove);
      stage.addEventListener("mouseleave", onLeave);
      stage.addEventListener("click", onClick);
    }

    return () => {
      disposed = true;
      cancelAnimationFrame(raf);
      io?.disconnect();
      ro?.disconnect();
      window.removeEventListener("resize", onResize);
      stage.removeEventListener("mousemove", onMove);
      stage.removeEventListener("mouseleave", onLeave);
      stage.removeEventListener("click", onClick);
      document.body.style.overflow = previousOverflow;
      word.classList.remove("is-drawn");
    };
  }, []);

  return (
    <main className="stage" id="stage" ref={stageRef}>
      <canvas className="wordmark-canvas" aria-hidden="true" ref={canvasRef} />
      <div className="wordmark-wrap">
        <h1 className="wordmark" ref={wordRef}>
          DADL
        </h1>
      </div>
      <a className="landing-docs-link" href="/docs">
        Docs
      </a>
    </main>
  );
}
