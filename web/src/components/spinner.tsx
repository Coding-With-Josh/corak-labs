'use client'

export interface SpinnerProps {
  /** Size in pixels (square). Default 40. */
  size?: number
  /** Stroke color of the arc. Default Apple gray. */
  color?: string
  /** Full rotation duration in seconds. Default 1.2. */
  speed?: number
  /** Extra Tailwind/classes. */
  className?: string
}

/**
 * Apple-style arc spinner.
 *
 * A single thick arc that rotates as a ring, with a trailing opacity gradient
 * created by a dashed stroke. CSS-only animation, no JavaScript timers.
 */
export default function Spinner({
  size = 40,
  color = '#999999',
  speed = 1.2,
  className = '',
}: SpinnerProps) {
  const strokeWidth = size * 0.12
  const radius = (size - strokeWidth) / 2
  const circumference = 2 * Math.PI * radius
  const dash = circumference * 0.4
  const gap = circumference * 0.6

  return (
    <div
      className={`spinner ${className}`}
      style={{
        '--spinner-size': `${size}px`,
        '--spinner-color': color,
        '--spinner-speed': `${speed}s`,
        width: size,
        height: size,
        display: 'inline-block',
      } as React.CSSProperties}
    >
      <svg
        width={size}
        height={size}
        viewBox="0 0 100 100"
        className="spinner-svg"
        style={{ animationDuration: `${speed}s` }}
      >
        <circle
          cx="50"
          cy="50"
          r={radius}
          fill="none"
          stroke={color}
          strokeWidth={strokeWidth}
          strokeDasharray={`${dash} ${gap}`}
          strokeLinecap="round"
          className="spinner-arc"
        />
      </svg>
    </div>
  )
}
