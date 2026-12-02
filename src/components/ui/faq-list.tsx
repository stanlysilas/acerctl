"use client";

import { useState, type PointerEvent } from "react";
import { FaChevronDown } from "react-icons/fa";

export type FaqItem = {
  question: string;
  answer: string;
};

export default function FaqList({ items }: { items: FaqItem[] }) {
  const [openIndex, setOpenIndex] = useState<number | null>(0);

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
    <div
      onPointerMove={moveSpotlight}
      className="group/faq relative isolate overflow-hidden rounded-xl border border-border bg-background/60 transition-[border-color,box-shadow] duration-300 hover:border-primary/50 hover:shadow-lg motion-reduce:transition-none"
    >
      <div
        aria-hidden="true"
        className="pointer-events-none absolute inset-0 z-0 opacity-0 transition-opacity duration-300 group-hover/faq:opacity-100 group-focus-within/faq:opacity-100 motion-reduce:transition-none"
        style={{
          background:
            "radial-gradient(420px circle at var(--spotlight-x, 50%) var(--spotlight-y, 50%), color-mix(in oklab, var(--primary) 16%, transparent), transparent 70%)",
        }}
      />

      <div className="relative z-10 divide-y divide-border">
        {items.map((item, index) => {
          const isOpen = openIndex === index;
          const panelId = `faq-panel-${index}`;
          const buttonId = `faq-button-${index}`;

          return (
            <div
              key={item.question}
              className={`transition-colors duration-200 ${isOpen ? "bg-card/50" : "hover:bg-card/30"}`}
            >
              <h3>
                <button
                  id={buttonId}
                  type="button"
                  aria-expanded={isOpen}
                  aria-controls={panelId}
                  onClick={() => setOpenIndex(isOpen ? null : index)}
                  className="flex w-full cursor-pointer items-center justify-between gap-4 p-5 text-left text-base font-medium text-foreground sm:p-6"
                >
                  <span>{item.question}</span>
                  <FaChevronDown
                    aria-hidden="true"
                    className={`size-3.5 shrink-0 text-muted-foreground transition-transform duration-300 ease-out motion-reduce:transition-none ${isOpen ? "rotate-180 text-foreground" : ""}`}
                  />
                </button>
              </h3>

              <div
                id={panelId}
                role="region"
                aria-labelledby={buttonId}
                className={`grid transition-[grid-template-rows,opacity] duration-300 ease-out motion-reduce:transition-none ${
                  isOpen
                    ? "grid-rows-[1fr] opacity-100"
                    : "grid-rows-[0fr] opacity-0"
                }`}
              >
                <div className="overflow-hidden">
                  <p className="px-5 pb-5 text-sm leading-6 text-muted-foreground sm:px-6 sm:pb-6">
                    {item.answer}
                  </p>
                </div>
              </div>
            </div>
          );
        })}
      </div>
    </div>
  );
}
