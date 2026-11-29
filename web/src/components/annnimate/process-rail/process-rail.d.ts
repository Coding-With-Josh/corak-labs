import type { ForwardRefExoticComponent, RefAttributes } from 'react';

export type ProcessRailStep = {
  num?: string;
  title: string;
  text: string;
  image?: string;
  video?: string;
  poster?: string;
  alt?: string;
};

export type ProcessRailProps = {
  className?: string;
  steps?: ProcessRailStep[];
  /** Scroll catch-up in seconds; 0 locks to the scroll. */
  scrub?: number;
  /** Bead diameter in px. */
  beadSize?: number;
  /** Hold the stage while the bead travels (desktop only). */
  sticky?: boolean;
  /** Seconds between a card brightening, its image and its number. */
  stagger?: number;
  /** Comma-separated breakpoints to disable: mobile, landscape, tablet, desktop. */
  disable?: string;
};

declare const ProcessRail: ForwardRefExoticComponent<
  ProcessRailProps & RefAttributes<HTMLElement>
>;

export default ProcessRail;
