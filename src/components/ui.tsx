import {
  useEffect,
  useState,
  type ButtonHTMLAttributes,
  type InputHTMLAttributes,
  type ReactNode,
  type SelectHTMLAttributes,
} from "react";
import { ChevronDown, X } from "lucide-react";

const control =
  "w-full min-w-0 h-7 rounded-md border border-border bg-background px-2 text-[13px]";

const variants = {
  primary: "bg-primary text-primary-foreground hover:brightness-110",
  secondary: "bg-secondary hover:brightness-95 dark:hover:brightness-110",
  ghost: "text-muted-foreground hover:bg-secondary hover:text-foreground",
  danger: "text-destructive hover:bg-destructive/10",
};

export function Button({
  variant = "secondary",
  className = "",
  ...props
}: ButtonHTMLAttributes<HTMLButtonElement> & { variant?: keyof typeof variants }) {
  return (
    <button
      type="button"
      className={`inline-flex h-7 shrink-0 items-center justify-center gap-1.5 whitespace-nowrap rounded-md px-3 font-medium disabled:pointer-events-none disabled:opacity-40 ${variants[variant]} ${className}`}
      {...props}
    />
  );
}

export function Field({ label, children }: { label: string; children: ReactNode }) {
  return (
    <label className="block">
      <span className="mb-1 block text-[11px] font-medium text-muted-foreground">{label}</span>
      {children}
    </label>
  );
}

export function Select({ className = "", ...props }: SelectHTMLAttributes<HTMLSelectElement>) {
  return (
    <span className="relative block">
      <select className={`${control} appearance-none pr-7 disabled:opacity-40 ${className}`} {...props} />
      <ChevronDown
        size={14}
        className="pointer-events-none absolute right-2 top-1/2 -translate-y-1/2 text-muted-foreground"
      />
    </span>
  );
}

export function TextInput({ className = "", ...props }: InputHTMLAttributes<HTMLInputElement>) {
  return <input type="text" className={`${control} ${className}`} {...props} />;
}

export function Slider({
  label,
  value,
  min,
  max,
  step,
  onChange,
  format,
}: {
  label: string;
  value: number;
  min: number;
  max: number;
  step: number;
  onChange: (n: number) => void;
  format: (n: number) => string;
}) {
  return (
    <label className="block">
      <span className="mb-1 flex justify-between text-[11px] font-medium text-muted-foreground">
        {label}
        <span className="tabular-nums text-foreground">{format(value)}</span>
      </span>
      <input
        type="range"
        className="w-full accent-primary"
        min={min}
        max={max}
        step={step}
        value={value}
        onChange={(e) => onChange(parseFloat(e.target.value))}
      />
    </label>
  );
}

export function Segmented<T extends string>({
  label,
  options,
  value,
  onChange,
}: {
  label: string;
  options: { value: T; label: string }[];
  value: T;
  onChange: (value: T) => void;
}) {
  return (
    <div role="group" aria-label={label} className="inline-flex shrink-0 rounded-lg bg-secondary p-0.5">
      {options.map((option) => (
        <button
          key={option.value}
          type="button"
          aria-pressed={option.value === value}
          onClick={() => onChange(option.value)}
          className={`h-6 whitespace-nowrap rounded-md px-3 font-medium ${
            option.value === value
              ? "bg-primary text-primary-foreground"
              : "text-muted-foreground hover:text-foreground"
          }`}
        >
          {option.label}
        </button>
      ))}
    </div>
  );
}

export function Group({ children }: { children: ReactNode }) {
  return <ul className="divide-y divide-border rounded-lg border border-border bg-card">{children}</ul>;
}

export function Row({
  title,
  detail,
  actions,
  children,
}: {
  title: ReactNode;
  detail?: ReactNode;
  actions?: ReactNode;
  children?: ReactNode;
}) {
  return (
    <li className="px-3 py-2.5">
      <div className="flex items-center gap-3">
        <div className="min-w-0 flex-1">
          <div className="truncate font-medium">{title}</div>
          {detail && <div className="truncate text-[11px] text-muted-foreground">{detail}</div>}
        </div>
        {actions && <div className="flex shrink-0 items-center gap-1.5">{actions}</div>}
      </div>
      {children}
    </li>
  );
}

export function Banner({
  tone,
  children,
  onDismiss,
}: {
  tone: "error" | "info";
  children: ReactNode;
  onDismiss?: () => void;
}) {
  return (
    <div
      role={tone === "error" ? "alert" : "status"}
      className={`flex items-start gap-2 rounded-md px-3 py-2 ${
        tone === "error" ? "bg-destructive/10 text-destructive" : "bg-secondary"
      }`}
    >
      <div className="selectable max-h-24 min-w-0 flex-1 overflow-auto break-words">{children}</div>
      {onDismiss && (
        <button type="button" aria-label="Dismiss" onClick={onDismiss} className="rounded p-0.5">
          <X size={14} />
        </button>
      )}
    </div>
  );
}

export function EmptyState({ title, children }: { title: string; children?: ReactNode }) {
  return (
    <div className="flex flex-col items-center gap-2 px-6 py-10 text-center">
      <p className="text-[15px] font-semibold">{title}</p>
      {children && <div className="max-w-xs text-muted-foreground">{children}</div>}
    </div>
  );
}

/** With no `pct`, the bar only shows that work is going on. */
export function ProgressBar({ pct, label }: { pct?: number; label: string }) {
  return (
    <div className="mt-2">
      <div
        role="progressbar"
        aria-label={label}
        aria-valuenow={pct}
        className="h-1 overflow-hidden rounded-full bg-secondary"
      >
        <div
          className={`h-full rounded-full bg-primary ${pct === undefined ? "w-1/3 animate-pulse" : ""}`}
          style={pct === undefined ? undefined : { width: `${pct}%` }}
        />
      </div>
      <p className="mt-1 truncate text-[11px] text-muted-foreground">{label}</p>
    </div>
  );
}

/** First click arms, second click does it. */
export function ConfirmButton({
  label,
  confirmLabel = "Delete?",
  onConfirm,
  disabled,
}: {
  label: ReactNode;
  confirmLabel?: string;
  onConfirm: () => void;
  disabled?: boolean;
}) {
  const [armed, setArmed] = useState(false);

  useEffect(() => {
    if (!armed) return;
    const timer = setTimeout(() => setArmed(false), 4000);
    return () => clearTimeout(timer);
  }, [armed]);

  return (
    <Button
      variant={armed ? "danger" : "ghost"}
      className={armed ? "bg-destructive/10" : ""}
      disabled={disabled}
      onBlur={() => setArmed(false)}
      onClick={() => {
        setArmed(!armed);
        if (armed) onConfirm();
      }}
    >
      {armed ? confirmLabel : label}
    </Button>
  );
}
