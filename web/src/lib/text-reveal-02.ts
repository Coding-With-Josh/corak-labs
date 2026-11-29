import gsap from "gsap";
import { SplitText } from "gsap/SplitText";
import { ScrollTrigger } from "gsap/ScrollTrigger";

// Phase 3: SplitText.register() touches window/document at import time, so
// registration must not run while Next.js prerenders the route on the server.
if (typeof window !== "undefined") {
  gsap.registerPlugin(SplitText, ScrollTrigger);
}

type RevealType = "lines" | "words" | "chars";

type TextReveal02Options = {
  ignoreManual?: boolean;
};

// Faithful port of the starter resource. No mask option: opacity is animated
// directly on the generated .line/.word/.char elements.
export function textReveal02(
  scope: ParentNode = document,
  delay = 0,
  { ignoreManual = false }: TextReveal02Options = {},
) {
  const CONFIG = {
    lines: { duration: 0.04, stagger: 0.03, ease: "power1.out" },
    words: { duration: 0.04, stagger: 0.03, ease: "power1.out" },
    chars: { duration: 0.04, stagger: 0.03, ease: "power1.out" },
    scrollStart: "top 85%",
    scrubStart: "top 80%",
    scrubEnd: "top 20%",
    once: true,
    markers: false,
  };

  const allSplitEls = Array.from(
    scope.querySelectorAll<HTMLElement>("[data-reveal-02]"),
  );
  const autoEls = ignoreManual
    ? allSplitEls
    : allSplitEls.filter((el) => !el.hasAttribute("data-manual"));

  gsap.set(autoEls, { visibility: "visible" });

  allSplitEls.forEach((el) => {
    const splitType = el.getAttribute("data-reveal-02") as RevealType | null;
    // Phase 3: unknown split values are ignored, never mutated.
    const c = splitType ? CONFIG[splitType] : undefined;
    if (!c || !splitType) return;

    let type: string;
    let linesClass: string | undefined;
    let wordsClass: string | undefined;
    let charsClass: string | undefined;

    switch (splitType) {
      case "lines":
        type = "lines";
        linesClass = "line";
        break;
      case "words":
        type = "words, lines";
        wordsClass = "word";
        linesClass = "line";
        break;
      case "chars":
        type = "chars, words, lines";
        charsClass = "char";
        wordsClass = "word";
        linesClass = "line";
        break;
      default:
        return;
    }

    const splitConfig = {
      type,
      autoSplit: true,
      ...(linesClass && { linesClass }),
      ...(wordsClass && { wordsClass }),
      ...(charsClass && { charsClass }),
    };

    // Phase 3: manual elements are split but stay hidden for a custom timeline.
    if (!ignoreManual && el.hasAttribute("data-manual")) {
      SplitText.create(el, splitConfig);
      return;
    }

    const scrollMode = el.getAttribute("data-scroll");
    const useScroll = el.hasAttribute("data-scroll");
    const useScrub = scrollMode === "scrub";

    SplitText.create(el, {
      ...splitConfig,
      onSplit(instance) {
        const durationValue = parseFloat(el.dataset.duration ?? "");
        const staggerValue = parseFloat(el.dataset.stagger ?? "");
        const delayValue = parseFloat(el.dataset.delay ?? "");
        const duration = Number.isNaN(durationValue) ? c.duration : durationValue;
        const stagger = Number.isNaN(staggerValue) ? c.stagger : staggerValue;
        const elDelay = Number.isNaN(delayValue) ? 0 : delayValue;
        const ease = el.dataset.ease || c.ease;

        const targets = (instance as unknown as Record<string, HTMLElement[]>)[
          splitType
        ];
        const once = el.hasAttribute("data-once")
          ? el.getAttribute("data-once") !== "false"
          : CONFIG.once;

        const tween: gsap.TweenVars = {
          opacity: 0.1,
          duration,
          stagger,
          // Scroll mode ignores the helper-level delay by design.
          delay: useScroll ? elDelay : elDelay + delay,
          immediateRender: true,
          ease,
        };

        if (useScrub) {
          tween.scrollTrigger = {
            trigger: el,
            start: CONFIG.scrubStart,
            end: CONFIG.scrubEnd,
            scrub: true,
            markers: CONFIG.markers,
            ...(once && { onLeave: (self) => self.kill(false) }),
          };
        } else if (useScroll) {
          const start = scrollMode || CONFIG.scrollStart;
          tween.scrollTrigger = {
            trigger: el,
            start: `clamp(${start})`,
            markers: CONFIG.markers,
            ...(once
              ? { once: true }
              : { toggleActions: "play none none reverse" }),
          };
        }

        // A previous split can leave the generated lines at the 0.1 from-state.
        // gsap.from() records the current value as its destination, which would
        // animate 0.1 -> 0.1 and leave the text faded forever. Reset first.
        gsap.set(targets, { opacity: 1 });
        return gsap.from(targets, tween);
      },
    });
  });
}
