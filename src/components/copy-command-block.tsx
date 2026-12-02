"use client";

import { useEffect, useRef, useState } from "react";
import { FaCheck, FaCopy } from "react-icons/fa6";

export default function CopyCommandBlock({ commands }: { commands: string[] }) {
  const [copied, setCopied] = useState(false);
  const timerRef = useRef<number | null>(null);
  const text = commands.join("\n");

  useEffect(() => {
    return () => {
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
    };
  }, []);

  async function handleCopy() {
    try {
      if (navigator.clipboard?.writeText) {
        await navigator.clipboard.writeText(text);
      } else {
        const textarea = document.createElement("textarea");
        textarea.value = text;
        textarea.setAttribute("readonly", "");
        textarea.style.position = "fixed";
        textarea.style.opacity = "0";
        document.body.appendChild(textarea);
        textarea.select();
        document.execCommand("copy");
        document.body.removeChild(textarea);
      }

      setCopied(true);
      if (timerRef.current !== null) {
        window.clearTimeout(timerRef.current);
      }
      timerRef.current = window.setTimeout(() => {
        setCopied(false);
        timerRef.current = null;
      }, 2000);
    } catch {
      setCopied(false);
    }
  }

  return (
    <div className="relative mt-5">
      <button
        type="button"
        onClick={() => void handleCopy()}
        aria-label={
          copied ? "Copied install commands" : "Copy install commands"
        }
        className="absolute right-2.5 top-2.5 z-10 inline-flex cursor-pointer items-center gap-1.5 rounded-md border border-border bg-card/90 px-2.5 py-1.5 font-mono text-xs text-muted-foreground transition-colors hover:border-primary/40 hover:text-foreground"
      >
        {copied ? (
          <>
            <FaCheck aria-hidden="true" className="size-3 text-foreground" />
            <span className="text-foreground">Copied</span>
          </>
        ) : (
          <>
            <FaCopy aria-hidden="true" className="size-3" />
            <span>Copy</span>
          </>
        )}
      </button>

      <pre
        data-native-scroll=""
        className="overflow-x-auto rounded-md border border-border/70 bg-background/80 p-4 pr-24 text-left font-mono text-xs leading-6 text-foreground sm:text-sm"
      >
        <code>{text}</code>
      </pre>
    </div>
  );
}
