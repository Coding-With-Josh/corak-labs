'use client'

export interface SpinnerProps {
  /** Size in pixels (square). Default 40. */
  size?: number
  /** Blade color. Default Apple gray. */
  color?: string
  /** Full rotation duration in seconds. Default 1.2. */
  speed?: number
  /** Extra Tailwind/classes. */
  className?: string
}

/**
 * Apple-style blade spinner.
 *
 * 12 rounded blades radiate from the centre and rotate as one disk.
 * CSS-only animation, no JavaScript timers. All layout math is done
 * inline so the component is self-contained and dependency-free.
 */
export default function Spinner({
  size = 40,
  color = '#999999',
  speed = 1.2,
  className = '',
}: SpinnerProps) {
  const bladeLength = size * 0.34
  const bladeWidth = size * 0.09
  const centre = size / 2
  const offset = centre - bladeWidth / 2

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
      <div className="spinner-disk" style={{ animationDuration: `${speed}s` }}>
        {[...Array(12)].map((_, i) => (
          <div
            key={i}
            className="spinner-blade"
            style={{
              width: bladeLength,
              height: bladeWidth,
              backgroundColor: color,
              borderRadius: bladeWidth / 2,
              position: 'absolute',
              transform: `translate(${offset}px, ${offset}px) rotate(${i * 30}deg)`,
              transformOrigin: 'left center',
            }}
          />
        ))}
      </div>
    </div>
  )
}
