import type { ForwardRefExoticComponent, RefAttributes } from 'react';

export type FloatingNavbarLink = {
  label: string;
  href: string;
};

export type FloatingNavbarProps = {
  className?: string;
  threshold?: number;
  duration?: number;
  ease?: string;
  mode?: 'toggle' | 'scrub';
  offset?: number;
  mark?: string;
  wordmark?: string;
  links?: FloatingNavbarLink[];
  ctaLabel?: string;
  ctaHref?: string;
  hideStartRef?: { current: HTMLElement | null } | null;
  hideStart?: HTMLElement | null;
};

declare const FloatingNavbar: ForwardRefExoticComponent<
  FloatingNavbarProps & RefAttributes<HTMLElement>
>;

export default FloatingNavbar;
