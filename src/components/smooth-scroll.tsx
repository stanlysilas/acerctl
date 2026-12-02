"use client";

import { useEffect } from "react";

function easeInOutCubic(t: number): number {
  return t < 0.5 ? 4 * t * t * t : 1 - Math.pow(-2 * t + 2, 3) / 2;
}

export default function SmoothScroll() {
  useEffect(() => {
    const reduceMotion = window.matchMedia(
      "(prefers-reduced-motion: reduce)",
    ).matches;
    if (reduceMotion) return;

    let currentY = window.scrollY;
    let targetY = window.scrollY;
    let wheelFrame: number | null = null;
    let anchorFrame: number | null = null;

    const maxScroll = () =>
      Math.max(0, document.documentElement.scrollHeight - window.innerHeight);

    const stopAnchorAnimation = () => {
      if (anchorFrame !== null) {
        cancelAnimationFrame(anchorFrame);
        anchorFrame = null;
      }
    };

    const stopWheelAnimation = () => {
      if (wheelFrame !== null) {
        cancelAnimationFrame(wheelFrame);
        wheelFrame = null;
      }
    };

    const animateWheel = () => {
      const diff = targetY - currentY;
      if (Math.abs(diff) < 0.5) {
        currentY = targetY;
        window.scrollTo(0, targetY);
        wheelFrame = null;
        return;
      }
      currentY += diff * 0.085;
      window.scrollTo(0, currentY);
      wheelFrame = requestAnimationFrame(animateWheel);
    };

    const onWheel = (event: WheelEvent) => {
      if (event.ctrlKey || event.metaKey || event.defaultPrevented) return;

      const target = event.target as HTMLElement | null;
      const scrollable = target?.closest("pre, [data-native-scroll]");
      if (scrollable && scrollable.scrollHeight > scrollable.clientHeight) {
        return;
      }

      event.preventDefault();
      stopAnchorAnimation();

      if (wheelFrame === null) {
        currentY = window.scrollY;
        targetY = currentY;
      }

      const delta =
        event.deltaMode === 1
          ? event.deltaY * 32
          : event.deltaMode === 2
            ? event.deltaY * window.innerHeight
            : event.deltaY;

      targetY = Math.max(0, Math.min(maxScroll(), targetY + delta * 0.85));

      if (wheelFrame === null) {
        wheelFrame = requestAnimationFrame(animateWheel);
      }
    };

    const scrollToElement = (element: HTMLElement) => {
      stopWheelAnimation();
      stopAnchorAnimation();

      const startY = window.scrollY;
      const scrollMarginTop =
        parseFloat(getComputedStyle(element).scrollMarginTop) || 0;
      const destinationY = Math.max(
        0,
        Math.min(
          maxScroll(),
          element.getBoundingClientRect().top + startY - scrollMarginTop,
        ),
      );

      const distance = destinationY - startY;
      if (Math.abs(distance) < 1) return;

      const duration = Math.min(1300, Math.max(650, Math.abs(distance) * 0.45));
      const startTime = performance.now();

      const step = (now: number) => {
        const elapsed = Math.min(1, (now - startTime) / duration);
        const nextY = startY + distance * easeInOutCubic(elapsed);
        window.scrollTo(0, nextY);
        currentY = nextY;
        targetY = nextY;

        if (elapsed < 1) {
          anchorFrame = requestAnimationFrame(step);
        } else {
          anchorFrame = null;
        }
      };

      anchorFrame = requestAnimationFrame(step);
    };

    const onClick = (event: MouseEvent) => {
      if (
        event.defaultPrevented ||
        event.button !== 0 ||
        event.metaKey ||
        event.ctrlKey ||
        event.shiftKey ||
        event.altKey
      ) {
        return;
      }

      const anchor = (event.target as HTMLElement | null)?.closest(
        'a[href^="#"]',
      ) as HTMLAnchorElement | null;
      if (!anchor) return;

      const hash = anchor.getAttribute("href");
      if (!hash || hash === "#") return;

      const destination = document.getElementById(hash.slice(1));
      if (!destination) return;

      event.preventDefault();
      window.history.pushState(null, "", hash);
      scrollToElement(destination);
    };

    const onTouchOrKey = () => {
      stopAnchorAnimation();
      stopWheelAnimation();
      currentY = window.scrollY;
      targetY = window.scrollY;
    };

    window.addEventListener("wheel", onWheel, { passive: false });
    document.addEventListener("click", onClick);
    window.addEventListener("touchstart", onTouchOrKey, { passive: true });
    window.addEventListener("keydown", onTouchOrKey);

    return () => {
      stopAnchorAnimation();
      stopWheelAnimation();
      window.removeEventListener("wheel", onWheel);
      document.removeEventListener("click", onClick);
      window.removeEventListener("touchstart", onTouchOrKey);
      window.removeEventListener("keydown", onTouchOrKey);
    };
  }, []);

  return null;
}
