'use client'

import React, { useEffect, useRef } from 'react'

import '../../app/media-01.css'
import { media01 } from '@/app/media-01'


const VIDEO_ID = 'demo-player'
const VIDEO_SRC = 'https://inspo-sec-9072.b-cdn.net/private/vidfinal-ios-optimized.mp4'

const Video = () => {
  const rootRef = useRef<HTMLDivElement>(null)

  useEffect(() => {
    const root = rootRef.current
    if (!root) return

    // Attach the media-01 controller to this player root.
    media01(root)

    return () => {
      // Cleanup: abort listeners for this root if React unmounts the section.
      const cleanups = (media01 as { cleanups?: WeakMap<Element, () => void> }).cleanups
      cleanups?.get(root)?.()
    }
  }, [])

  return (
    <section className="relative w-full">
      <div
        ref={rootRef}
        className="media-01"
        data-media-01-player={VIDEO_ID}
        data-media-modal
        role="dialog"
        aria-modal="true"
        aria-label="Custom video player"
        hidden
      >
        <div className="backdrop" data-media-close aria-hidden="true" />

        <div className="frame">
          <button className="close" type="button" data-media-close aria-label="Close video player">
            <svg viewBox="0 0 24 24" aria-hidden="true">
              <path d="M6 6l12 12M18 6 6 18" />
            </svg>
          </button>

          <section className="shell" data-media-shell>
            <div className="stage" data-media-stage>
              <video
                className="video"
                data-media-video
                data-default-speed="1.5"
                data-src={VIDEO_SRC}
                preload="none"
                playsInline
              />

              <div className="loader" aria-hidden="true">
                <svg viewBox="0 0 19 19">
                  <path
                    d="M9.5 2.938v2.625 m0 7.875v2.624 M2.938 9.5h2.625 m7.875 0h2.624 M4.86 4.86l1.856 1.856 m5.569 5.568l1.856 1.856 m-9.28 0l1.855-1.856 m5.569-5.568L14.14 4.86"
                    strokeLinecap="round"
                    strokeWidth="1.875"
                  />
                </svg>
              </div>

              <div className="shade" aria-hidden="true" />
              <div className="pulse" data-media-pulse aria-hidden="true">
                <svg className="pulse-play" viewBox="0 0 36 36">
                  <path d="M11.45 8.68C9.7 7.78 7.7 9 7.7 10.96V25.04C7.7 27 9.7 28.22 11.45 27.32L23.95 20.86C25.96 19.82 27.9 19.12 27.9 18C27.9 16.88 25.96 16.18 23.95 15.14L11.45 8.68Z" />
                </svg>
                <svg className="pulse-pause" viewBox="0 0 36 36">
                  <rect x="10" y="8" width="6.5" height="20" rx="1.75" />
                  <rect x="19.5" y="8" width="6.5" height="20" rx="1.75" />
                </svg>
              </div>

              <button
                className="center-toggle"
                type="button"
                data-media-center-toggle
                aria-label="Play video"
              >
                <svg className="center-play" viewBox="0 0 36 36" aria-hidden="true">
                  <path d="M11.45 8.68C9.7 7.78 7.7 9 7.7 10.96V25.04C7.7 27 9.7 28.22 11.45 27.32L23.95 20.86C25.96 19.82 27.9 19.12 27.9 18C27.9 16.88 25.96 16.18 23.95 15.14L11.45 8.68Z" />
                </svg>
                <svg className="center-pause" viewBox="0 0 36 36" aria-hidden="true">
                  <rect x="10" y="8" width="6.5" height="20" rx="1.75" />
                  <rect x="19.5" y="8" width="6.5" height="20" rx="1.75" />
                </svg>
              </button>

              <div className="seek">
                <div className="preview" data-media-preview-card aria-hidden="true">
                  <video
                    className="thumb"
                    data-media-preview-video
                    data-src={VIDEO_SRC}
                    preload="none"
                    playsInline
                    muted
                  />
                  <div className="meta">
                    <span data-media-preview-time>0:00</span>
                    <span data-media-preview-title>Opening</span>
                  </div>
                </div>

                <div
                  className="timeline"
                  data-media-timeline
                  role="slider"
                  tabIndex={0}
                  aria-label="Seek video"
                  aria-valuemin={0}
                  aria-valuemax={0}
                  aria-valuenow={0}
                  aria-valuetext="0:00"
                >
                  <div className="track" data-media-chapter-track />
                  <div className="scrubber" data-media-scrubber />
                </div>
              </div>

              <div className="controls">
                <button
                  className="control play"
                  type="button"
                  data-media-play
                  aria-label="Play video"
                >
                  <svg className="morph" viewBox="0 0 36 36" aria-hidden="true">
                    <defs>
                      <filter
                        id="media-01-round-icon"
                        data-media-round-filter
                        x="-18%"
                        y="-18%"
                        width="136%"
                        height="136%"
                        colorInterpolationFilters="sRGB"
                      >
                        <feGaussianBlur in="SourceGraphic" stdDeviation="0.7" result="blur" />
                        <feColorMatrix
                          in="blur"
                          mode="matrix"
                          values="1 0 0 0 0  0 1 0 0 0  0 0 1 0 0  0 0 0 22 -10"
                        />
                      </filter>
                    </defs>
                    <path
                      data-media-play-path
                      filter="url(#media-01-round-icon)"
                      d="M 11 10 L 18 13.74 L 18 22.28 L 11 26 Z M 18 13.74 L 26 18 L 26 18 L 18 22.28 Z"
                    />
                  </svg>
                </button>

                <div className="volume">
                  <button
                    className="control mute"
                    type="button"
                    data-media-mute
                    aria-label="Mute video"
                  >
                    <svg className="volume-icon volume-low" viewBox="0 0 24 24" aria-hidden="true">
                      <path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z" />
                    </svg>
                    <svg className="volume-icon volume-mid" viewBox="0 0 24 24" aria-hidden="true">
                      <path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z" />
                      <path d="M16 9a5 5 0 0 1 0 6" />
                    </svg>
                    <svg className="volume-icon volume-high" viewBox="0 0 24 24" aria-hidden="true">
                      <path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z" />
                      <path d="M16 9a5 5 0 0 1 0 6" />
                      <path d="M19.364 18.364a9 9 0 0 0 0-12.728" />
                    </svg>
                    <svg className="volume-icon muted" viewBox="0 0 24 24" aria-hidden="true">
                      <path d="M11 4.702a.705.705 0 0 0-1.203-.498L6.413 7.587A1.4 1.4 0 0 1 5.416 8H3a1 1 0 0 0-1 1v6a1 1 0 0 0 1 1h2.416a1.4 1.4 0 0 1 .997.413l3.383 3.384A.705.705 0 0 0 11 19.298z" />
                      <line x1="22" x2="16" y1="9" y2="15" />
                      <line x1="16" x2="22" y1="9" y2="15" />
                    </svg>
                  </button>
                  <input
                    className="range"
                    data-media-volume
                    type="range"
                    min="0"
                    max="1"
                    step="0.01"
                    value="1"
                    aria-label="Volume"
                  />
                </div>

                <div className="time" aria-live="off">
                  <span data-media-current>0:00</span>
                  <span aria-hidden="true">/</span>
                  <span data-media-duration>0:00</span>
                </div>

                <div className="speed" data-media-speed>
                  <button
                    className="control speed-toggle"
                    type="button"
                    data-media-speed-toggle
                    aria-label="Playback speed"
                    aria-expanded="false"
                  >
                    <span data-media-speed-label>1.5x</span>
                  </button>
                  <div className="speed-menu" data-media-speed-menu hidden>
                    <button type="button" data-media-speed-option data-speed="1">1x</button>
                    <button type="button" data-media-speed-option data-speed="1.25">1.25x</button>
                    <button type="button" data-media-speed-option data-speed="1.5">1.5x</button>
                    <button type="button" data-media-speed-option data-speed="1.75">1.75x</button>
                    <button type="button" data-media-speed-option data-speed="2">2x</button>
                  </div>
                </div>

                <button
                  className="control pip"
                  type="button"
                  data-media-pip
                  aria-label="Enter picture in picture"
                >
                  <svg viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M21 9V6a2 2 0 0 0-2-2H4a2 2 0 0 0-2 2v10c0 1.1.9 2 2 2h4" />
                    <rect width="10" height="7" x="12" y="13" rx="2" />
                  </svg>
                </button>

                <button
                  className="control full"
                  type="button"
                  data-media-fullscreen
                  aria-label="Enter fullscreen"
                >
                  <svg className="enter" viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M8 3H5a2 2 0 0 0-2 2v3" />
                    <path d="M21 8V5a2 2 0 0 0-2-2h-3" />
                    <path d="M3 16v3a2 2 0 0 0 2 2h3" />
                    <path d="M16 21h3a2 2 0 0 0 2-2v-3" />
                  </svg>
                  <svg className="exit" viewBox="0 0 24 24" aria-hidden="true">
                    <path d="M9 4v5H4M20 9h-5V4M15 20v-5h5M4 15h5v5" />
                  </svg>
                </button>
              </div>
            </div>

            <ul className="chapters" hidden>
              <li data-media-chapter data-start="0" data-title="Intro" />
              <li data-media-chapter data-start="9" data-title="Why Details" />
              <li data-media-chapter data-start="45" data-title="Filtering" />
              <li data-media-chapter data-start="72" data-title="Combining filters" />
              <li data-media-chapter data-start="102" data-title="Saving inspo" />
              <li data-media-chapter data-start="117" data-title="The vault" />
              <li data-media-chapter data-start="161" data-title="Outro" />
            </ul>
          </section>
        </div>
      </div>
    </section>
  )
}

export default Video
