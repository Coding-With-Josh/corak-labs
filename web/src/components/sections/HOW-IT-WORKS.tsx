import ProcessRail from '@/components/annnimate/process-rail/process-rail';
import type { ProcessRailStep } from '@/components/annnimate/process-rail/process-rail';

const STEPS: ProcessRailStep[] = [
  {
    num: '01',
    title: 'Recognition',
    text: 'It notices what people actually do, not just what they say, and spots the pattern.',
    video: '/step-1.mp4',
    alt: '',
  },
  {
    num: '02',
    title: 'Assimilation',
    text: "It understands how that pattern fits into a person's day, and adjusts as they change.",
    image: '/step-2.png',
    alt: '',
  },
  {
    num: '03',
    title: 'Retention',
    text: 'It remembers the pattern and keeps it up to date as habits shift.',
    image: '/step-3.png',
    alt: '',
  },
];

export const HowItWorks = () => {
  return <ProcessRail steps={STEPS} scrub={0.6} beadSize={10} sticky stagger={0.08} />;
};
