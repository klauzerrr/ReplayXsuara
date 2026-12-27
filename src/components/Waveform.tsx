import { useEffect, useRef } from "react";

interface WaveformProps {
  data: number[];
  active: boolean;
  height?: number;
}

export function Waveform({ data, active, height = 112 }: WaveformProps) {
  const canvasRef = useRef<HTMLCanvasElement | null>(null);

  useEffect(() => {
    const canvas = canvasRef.current;
    if (!canvas) return;
    const ctx = canvas.getContext("2d");
    if (!ctx) return;

    const dpr = window.devicePixelRatio || 1;
    const rect = canvas.getBoundingClientRect();
    const w = Math.max(100, Math.floor(rect.width));
    const h = height;

    if (canvas.width !== w * dpr || canvas.height !== h * dpr) {
      canvas.width = w * dpr;
      canvas.height = h * dpr;
    }

    ctx.setTransform(dpr, 0, 0, dpr, 0, 0);
    ctx.clearRect(0, 0, w, h);

    // Subtle center baseline
    const midY = h / 2;
    ctx.strokeStyle = "rgba(139, 92, 246, 0.16)";
    ctx.lineWidth = 1;
    ctx.beginPath();
    ctx.moveTo(0, midY);
    ctx.lineTo(w, midY);
    ctx.stroke();

    const bars = data.length > 0 ? data : Array(72).fill(0);
    const gap = 3;
    const barW = Math.max(2, (w - gap * (bars.length - 1)) / bars.length);

    const grad = ctx.createLinearGradient(0, 0, w, 0);
    if (active) {
      grad.addColorStop(0, "#3B82F6");
      grad.addColorStop(0.5, "#8B5CF6");
      grad.addColorStop(1, "#A855F7");
    } else {
      grad.addColorStop(0, "rgba(75, 85, 99, 0.35)");
      grad.addColorStop(1, "rgba(107, 114, 128, 0.35)");
    }
    ctx.fillStyle = grad;

    for (let i = 0; i < bars.length; i++) {
      const amp = active ? Math.min(1, Math.max(0.03, bars[i] * 1.45)) : 0.04;
      const barH = Math.max(3, amp * (h - 14));
      const x = i * (barW + gap);
      const y = midY - barH / 2;
      const r = Math.min(barW / 2, 3);
      ctx.beginPath();
      ctx.roundRect(x, y, barW, barH, r);
      ctx.fill();
    }
  }, [data, active, height]);

  return (
    <canvas
      ref={canvasRef}
      style={{ height }}
      className="w-full block rounded-lg"
    />
  );
}
