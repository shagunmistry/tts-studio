import type { ReactNode } from "react";

/** Also the window's drag handle. Children do not inherit dragging. */
export default function PageHeader({ title, children }: { title: string; children?: ReactNode }) {
  return (
    <header
      data-tauri-drag-region
      className="flex h-[52px] shrink-0 items-center gap-3 border-b border-border px-4"
    >
      <h1 data-tauri-drag-region className="flex-1 truncate text-[15px] font-semibold">
        {title}
      </h1>
      {children}
    </header>
  );
}
