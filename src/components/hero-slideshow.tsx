"use client";

import Image from "next/image";
import { useEffect, useState } from "react";
import { FaChevronLeft, FaChevronRight } from "react-icons/fa";
import { Button } from "@/components/ui/button";
import { Card } from "@/components/ui/card";

const slides = [
  {
    src: "/images/dashboard.png",
    alt: "AcerCtl dashboard showing laptop temperatures and fan speeds",
    label: "Hardware dashboard",
  },
  {
    src: "/images/cooling-fan-modes.png",
    alt: "AcerCtl cooling page showing AcerCtl, Automatic, Max, and Custom fan modes",
    label: "Cooling modes",
  },
  {
    src: "/images/keyboard-lighting.png",
    alt: "AcerCtl keyboard lighting controls with color, effects, display sync, and inactivity behavior",
    label: "Keyboard lighting",
  },
  {
    src: "/images/presets.png",
    alt: "AcerCtl local presets with saved settings groups and ready-to-use setups",
    label: "Local presets",
  },
];

export default function HeroSlideshow() {
  const [active, setActive] = useState(0);

  useEffect(() => {
    if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
    const timer = window.setInterval(
      () => setActive((current) => (current + 1) % slides.length),
      6000,
    );
    return () => window.clearInterval(timer);
  }, []);

  const goTo = (direction: -1 | 1) => {
    setActive(
      (current) => (current + direction + slides.length) % slides.length,
    );
  };

  return (
    <div className="mx-auto w-full max-w-150">
      <Card className="relative aspect-16/12 overflow-hidden border-border/80 bg-[#10142d] p-0">
        {slides.map((slide, index) => (
          <Image
            key={slide.src}
            src={slide.src}
            alt={slide.alt}
            fill
            priority={index === 0}
            sizes="(max-width: 768px) 100vw, 600px"
            className={`object-contain object-center transition-opacity duration-700 motion-reduce:transition-none ${
              index === active ? "opacity-100" : "pointer-events-none opacity-0"
            }`}
            aria-hidden={index !== active}
          />
        ))}
      </Card>
      <div className="mt-3 flex items-center justify-between gap-4">
        <p className="text-sm text-muted-foreground" aria-live="polite">
          {slides[active].label}
        </p>
        <div className="flex items-center gap-2">
          <Button
            variant="outline"
            size="icon"
            aria-label="Previous screenshot"
            onClick={() => goTo(-1)}
          >
            <FaChevronLeft aria-hidden="true" className="size-3.5" />
          </Button>
          <div
            className="flex items-center gap-1"
            role="group"
            aria-label="Choose screenshot"
          >
            {slides.map((slide, index) => (
              <Button
                key={slide.src}
                variant="ghost"
                size="icon"
                className="size-8"
                aria-label={`Show ${slide.label}`}
                aria-pressed={index === active}
                onClick={() => setActive(index)}
              >
                <span
                  className={`size-2 rounded-full transition-colors ${
                    index === active ? "bg-primary" : "bg-muted-foreground/40"
                  }`}
                />
              </Button>
            ))}
          </div>
          <Button
            variant="outline"
            size="icon"
            aria-label="Next screenshot"
            onClick={() => goTo(1)}
          >
            <FaChevronRight aria-hidden="true" className="size-3.5" />
          </Button>
        </div>
      </div>
    </div>
  );
}
