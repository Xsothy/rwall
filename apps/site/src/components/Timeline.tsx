"use client";
// After Aceternity UI's Timeline (https://ui.aceternity.com/components/timeline): sticky step
// labels and a line that fills as you scroll. Colours come from this site's tokens, so it
// follows the light/dark toggle; the demo's heading moved out to the page using it.
import { useScroll, useTransform, motion, useReducedMotion } from "motion/react";
import React, { useEffect, useRef, useState } from "react";

export interface TimelineEntry {
  title: string;
  content: React.ReactNode;
  id?: string;
}

export const Timeline = ({ data, label }: { data: TimelineEntry[]; label?: string }) => {
  const ref = useRef<HTMLOListElement>(null);
  const containerRef = useRef<HTMLDivElement>(null);
  const [height, setHeight] = useState(0);
  const reduce = useReducedMotion();

  useEffect(() => {
    const el = ref.current;
    if (!el) return;
    // pictures load after the first layout, so keep the line as long as the list
    const measure = () => setHeight(el.getBoundingClientRect().height);
    measure();
    if (typeof ResizeObserver === "undefined") return;
    const ro = new ResizeObserver(measure);
    ro.observe(el);
    return () => ro.disconnect();
  }, []);

  const { scrollYProgress } = useScroll({
    target: containerRef,
    offset: ["start 10%", "end 50%"],
  });

  const heightTransform = useTransform(scrollYProgress, [0, 1], [0, height]);
  const opacityTransform = useTransform(scrollYProgress, [0, 0.1], [0, 1]);

  return (
    <div className="w-full font-sans" ref={containerRef}>
      <div className="relative mx-auto pb-10">
        <ol ref={ref} aria-label={label} className="relative m-0 list-none p-0">
          {data.map((item, index) => (
            <li
              key={index}
              id={item.id}
              className="flex justify-start pt-10 md:pt-28 md:gap-10 scroll-mt-24"
            >
              <div className="sticky flex flex-col md:flex-row z-10 items-center top-28 self-start max-w-xs lg:max-w-sm md:w-full">
                <div className="h-10 absolute left-3 md:left-3 w-10 rounded-full bg-[var(--ground)] flex items-center justify-center">
                  <div className="h-4 w-4 rounded-full bg-[var(--sunk)] border border-[var(--line)] p-2" />
                </div>
                <p aria-hidden="true" className="hidden md:block m-0 text-xl md:pl-20 md:text-5xl font-extrabold leading-none text-[var(--muted)] [font-family:var(--f-display)]">
                  {item.title}
                </p>
              </div>

              <div className="relative pl-20 pr-0 md:pl-4 w-full min-w-0">
                <p className="md:hidden block m-0 text-2xl mb-3 text-left font-extrabold text-[var(--muted)] [font-family:var(--f-display)]">
                  {item.title}
                </p>
                {item.content}
              </div>
            </li>
          ))}
        </ol>
        <div
          aria-hidden="true"
          style={{
            height: height + "px",
          }}
          className="absolute md:left-8 left-8 top-0 overflow-hidden w-[2px] bg-[linear-gradient(to_bottom,var(--tw-gradient-stops))] from-transparent from-[0%] via-[var(--line)] to-transparent to-[99%] [mask-image:linear-gradient(to_bottom,transparent_0%,black_10%,black_90%,transparent_100%)]"
        >
          <motion.div
            style={reduce ? { height: "100%" } : { height: heightTransform, opacity: opacityTransform }}
            className="absolute inset-x-0 top-0 w-[2px] bg-gradient-to-t from-[var(--sun)] via-[var(--night)] to-transparent from-[0%] via-[10%] rounded-full"
          />
        </div>
      </div>
    </div>
  );
};
