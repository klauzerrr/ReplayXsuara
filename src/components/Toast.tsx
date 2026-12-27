import { AlertCircle, CheckCircle2, Info, X } from "lucide-react";
import { useReplayXStore } from "../stores/useReplayXStore";

export function ToastContainer() {
  const toasts = useReplayXStore((s) => s.toasts);
  const dismissToast = useReplayXStore((s) => s.dismissToast);

  if (toasts.length === 0) return null;

  return (
    <div className="fixed bottom-4 right-4 z-50 flex flex-col gap-2 max-w-sm">
      {toasts.map((t) => {
        const Icon =
          t.type === "success"
            ? CheckCircle2
            : t.type === "error"
            ? AlertCircle
            : Info;
        const colors =
          t.type === "success"
            ? "border-emerald-500/40 bg-[#14201c] text-emerald-200"
            : t.type === "error"
            ? "border-red-500/40 bg-[#211417] text-red-200"
            : "border-blue-500/40 bg-[#141a26] text-blue-200";
        return (
          <div
            key={t.id}
            className={`flex items-center gap-2.5 px-3.5 py-2.5 rounded-xl border shadow-xl text-xs font-medium backdrop-blur-md ${colors}`}
          >
            <Icon className="w-4 h-4 shrink-0" />
            <span className="flex-1">{t.text}</span>
            <button
              onClick={() => dismissToast(t.id)}
              className="opacity-60 hover:opacity-100"
            >
              <X className="w-3.5 h-3.5" />
            </button>
          </div>
        );
      })}
    </div>
  );
}
