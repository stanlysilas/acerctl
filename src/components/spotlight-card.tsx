"use client";

import type { HTMLAttributes, PointerEvent, ReactNode } from "react";
import { Card } from "@/components/ui/card";

type SpotlightCardProps = HTMLAttributes<HTMLDivElement> & {
  children: ReactNode;
};

export default function SpotlightCard({
  children,
  className = "",
  ...props
}: SpotlightCardProps) {
  function moveSpotlight(event: PointerEvent<HTMLDivElement>) {
    if (event.pointerType !== "mouse") return;
    const bounds = event.currentTarget.getBoundingClientRect();
    event.currentTarget.style.setProperty(
      "--spotlight-x",
      `${event.clientX - bounds.left}px`,
    );
    event.currentTarget.style.setProperty(
      "--spotlight-y",
      `${event.clientY - bounds.top}px`,
    );
  }

  return (
    <Card
      {...props}
      onPointerMove={moveSpotlight}
      className={`group relative isolate overflow-hidden transition-[border-color,box-shadow] duration-300 hover:border-primary/50 hover:shadow-lg motion-reduce:transition-none ${className}`.trim()}
    >
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 z-0 opacity-0 transition-opacity duration-300 group-hover:opacity-100 group-focus-within:opacity-100 motion-reduce:transition-none"
        style={{
          background:
            "radial-gradient(360px circle at var(--spotlight-x, 50%) var(--spotlight-y, 50%), color-mix(in oklab, var(--primary) 18%, transparent), transparent 70%)",
        }}
      />
      <div className="relative z-10">{children}</div>
    </Card>
  );
}
