"use client";

export function media01(scope: Document | Element = document) {
  const roots: Element[] = [];
  if (scope && (scope as Element).matches?.("[data-media-01-player]")) {
    roots.push(scope as Element);
  }
  roots.push(...(scope || document).querySelectorAll("[data-media-01-player]"));

  roots.forEach((rootEl) => {
    const root = rootEl as HTMLElement;
    const playerId = root.getAttribute("data-media-01-player") || "";
    const modal = root.matches("[data-media-modal]") ? root : root.querySelector("[data-media-modal]");
    const shell = root.querySelector("[data-media-shell]");
    const stage = root.querySelector("[data-media-stage]");
    const video = root.querySelector("[data-media-video]") as HTMLVideoElement;
    const previewVideo = root.querySelector("[data-media-preview-video]") as HTMLVideoElement;
    const playButton = root.querySelector("[data-media-play]") as HTMLButtonElement;
    const muteButton = root.querySelector("[data-media-mute]") as HTMLButtonElement;
    const volumeInput = root.querySelector("[data-media-volume]") as HTMLInputElement;
    const speedRoot = root.querySelector("[data-media-speed]") as HTMLElement;
    const speedButton = root.querySelector("[data-media-speed-toggle]") as HTMLButtonElement;
    const speedMenu = root.querySelector("[data-media-speed-menu]") as HTMLElement;
    const speedLabel = root.querySelector("[data-media-speed-label]") as HTMLElement;
    const speedOptions = [...root.querySelectorAll("[data-media-speed-option]")] as HTMLButtonElement[];
    const pipButton = root.querySelector("[data-media-pip]") as HTMLButtonElement;
    const fullscreenButton = root.querySelector("[data-media-fullscreen]") as HTMLButtonElement;
    const centerButton = root.querySelector("[data-media-center-toggle]") as HTMLButtonElement;
    const currentTimeNode = root.querySelector("[data-media-current]") as HTMLElement;
    const durationNode = root.querySelector("[data-media-duration]") as HTMLElement;
    const timeline = root.querySelector("[data-media-timeline]") as HTMLElement;
    const chapterTrack = root.querySelector("[data-media-chapter-track]") as HTMLElement;
    const scrubber = root.querySelector("[data-media-scrubber]") as HTMLElement;
    const previewCard = root.querySelector("[data-media-preview-card]") as HTMLElement;
    const previewTimeNode = root.querySelector("[data-media-preview-time]") as HTMLElement;
    const previewTitleNode = root.querySelector("[data-media-preview-title]") as HTMLElement;
    const closeButtons = [...root.querySelectorAll("[data-media-close]")] as HTMLElement[];
    const playPath = root.querySelector("[data-media-play-path]") as SVGPathElement;
    const roundFilter = root.querySelector("[data-media-round-filter]") as SVGElement;
    const pulse = root.querySelector("[data-media-pulse]") as HTMLElement;

    if (!shell || !stage || !video || !previewVideo || !playButton || !muteButton || !volumeInput
      || !speedRoot || !speedButton || !speedMenu || !speedLabel || !speedOptions.length
      || !pipButton || !fullscreenButton || !centerButton || !timeline || !chapterTrack || !scrubber || !pulse) {
      return;
    }

    const modalEl = modal as HTMLElement;

    // Always-open: reveal immediately, no trigger buttons needed.
    if (modalEl) {
      modalEl.hidden = false;
      root.classList.remove("is-closing");
    }

    const webkitVideo = video as HTMLVideoElement & {
      webkitPreservesPitch?: boolean;
      webkitSetPresentationMode?: (mode: string) => void;
      webkitSupportsPresentationMode?: (mode: string) => boolean;
      webkitPresentationMode?: string;
      webkitEnterFullscreen?: () => void;
    };

    let lastVolume = Number(volumeInput.value) || 1;
    let chapters: { start: number; end: number; title: string }[] = [];
    let segmentParts: { start: number; end: number; element: HTMLElement; fill: HTMLElement }[] = [];
    let playIconFrame = 0;
    let playIconProgress = 0;
    let playIconTarget: 0 | 1 | null = null;
    let isMediaLoaded = false;
    let currentSpeed = parseSpeed(video.getAttribute("data-default-speed") || "") || 1;
    let previewFrame = 0;
    const volumeClasses = ["is-volume-low", "is-volume-mid", "is-volume-high"];

    const playIconShapes = {
      play: [[[11, 10], [18, 13.74], [18, 22.28], [11, 26]], [[18, 13.74], [26, 18], [26, 18], [18, 22.28]]],
      pause: [[[11, 10], [17, 10], [17, 26], [11, 26]], [[20, 10], [26, 10], [26, 26], [20, 26]]],
    };

    if (roundFilter && playPath) {
      const safeId = playerId.replace(/[^a-zA-Z0-9_-]/g, "-") || `player-0`;
      roundFilter.id = `media-01-round-icon-${safeId}`;
      playPath.setAttribute("filter", `url(#media-01-round-icon-${safeId})`);
    }

    previewVideo.muted = true;
    previewVideo.playsInline = true;

    function shouldUseIosSource() {
      return /iPad|iPhone|iPod/.test(navigator.userAgent) || (navigator.platform === "MacIntel" && navigator.maxTouchPoints > 1);
    }

    function getMediaSource(media: HTMLVideoElement) {
      const source = media.getAttribute("data-src");
      const iosSource = media.getAttribute("data-ios-src");
      return shouldUseIosSource() && iosSource ? iosSource : source;
    }

    function loadMedia() {
      if (isMediaLoaded) return;
      isMediaLoaded = true;
      ([[video, "auto"], [previewVideo, "metadata"]] as [HTMLVideoElement, string][]).forEach(([media, preload]: [HTMLVideoElement, string]) => {
        const source = getMediaSource(media);
        if (source && !media.getAttribute("src")) media.setAttribute("src", source);
        media.preload = preload as HTMLMediaElement["preload"];
        if (source || media.getAttribute("src")) media.load();
      });
      setPlaybackSpeed(currentSpeed, { includeDefault: true });
    }

    function getDuration() {
      return Number.isFinite(video.duration) ? video.duration : 0;
    }

    function clamp(value: number, min: number, max: number) {
      return Math.min(Math.max(value, min), max);
    }

    function formatTime(value: number) {
      if (!Number.isFinite(value)) return "0:00";
      const total = Math.max(0, Math.floor(value));
      const hours = Math.floor(total / 3600);
      const minutes = Math.floor((total % 3600) / 60);
      const seconds = total % 60;
      const paddedSeconds = String(seconds).padStart(2, "0");
      return hours > 0 ? `${hours}:${String(minutes).padStart(2, "0")}:${paddedSeconds}` : `${minutes}:${paddedSeconds}`;
    }

    function parseSpeed(value: string | number) {
      const speed = Number(value);
      return Number.isFinite(speed) && speed > 0 ? speed : null;
    }

    function formatSpeed(value: number) {
      return `${Number(value.toFixed(2))}x`;
    }

    function setPlaybackSpeed(speed: number, { includeDefault = false } = {}) {
      try {
        if (includeDefault) video.defaultPlaybackRate = speed;
        video.preservesPitch = true;
        webkitVideo.webkitPreservesPitch = true;
      } catch {}
      video.playbackRate = speed;
    }

    function isVideoPlaying() {
      return !video.paused && !video.ended;
    }

    function isTouchInteraction(event: PointerEvent | MouseEvent | null = null) {
      return (event as PointerEvent | null)?.pointerType === "touch" || false;
    }

    function easeOutQuart(progress: number) {
      return 1 - Math.pow(1 - progress, 4);
    }

    function getSubpath(points: number[][]) {
      const lines = points.map((point, index) => {
        const command = index === 0 ? "M" : "L";
        return `${command} ${point[0].toFixed(2)} ${point[1].toFixed(2)}`;
      }).join(" ");
      return `${lines} Z`;
    }

    function renderPlayIcon(progress: number) {
      if (!playPath) return;
      const subpaths = playIconShapes.play.map((playPoints, pathIndex) => {
        const pausePoints = playIconShapes.pause[pathIndex];
        const points = playPoints.map((point, pointIndex) => {
          const pausePoint = pausePoints[pointIndex];
          return [point[0] + (pausePoint[0] - point[0]) * progress, point[1] + (pausePoint[1] - point[1]) * progress];
        });
        return getSubpath(points);
      });
      playPath.setAttribute("d", subpaths.join(" "));
    }

    function morphPlayIcon(isPlaying: boolean) {
      const target = isPlaying ? 1 : 0;
      if (playIconTarget === target) return;
      playIconTarget = target;
      cancelAnimationFrame(playIconFrame);
      const startProgress = playIconProgress;
      const distance = target - startProgress;
      const startTime = performance.now();
      const duration = 240;
      function tick(now: number) {
        const elapsed = Math.min((now - startTime) / duration, 1);
        const eased = easeOutQuart(elapsed);
        playIconProgress = startProgress + distance * eased;
        renderPlayIcon(playIconProgress);
        if (elapsed < 1) playIconFrame = requestAnimationFrame(tick);
        else { playIconProgress = target; renderPlayIcon(playIconProgress); }
      }
      playIconFrame = requestAnimationFrame(tick);
    }

    function readChapters() {
      const duration = getDuration();
      const data = [...root.querySelectorAll("[data-media-chapter]")]
        .map((item) => ({ start: Number(item.getAttribute("data-start")), title: item.getAttribute("data-title") || "" }))
        .filter((item) => Number.isFinite(item.start) && item.start >= 0)
        .sort((a, b) => a.start - b.start);
      if (!data.length || data[0].start > 0) data.unshift({ start: 0, title: "" });
      const deduped = data.filter((item, index, list) => index === 0 || item.start !== list[index - 1].start);
      chapters = deduped
        .filter((item) => !duration || item.start < duration)
        .map((item, index, list) => ({ start: item.start, end: list[index + 1]?.start ?? duration, title: item.title }))
        .filter((item) => !duration || item.end > item.start);
    }

    function renderChapters() {
      const duration = getDuration();
      readChapters();
      chapterTrack.textContent = "";
      segmentParts = [];
      if (!duration || !chapters.length) {
        const segment = document.createElement("span");
        const fill = document.createElement("span");
        segment.className = "chapter";
        fill.className = "fill";
        segment.append(fill);
        chapterTrack.append(segment);
        segmentParts.push({ start: 0, end: duration || 1, element: segment, fill });
        updateTimeline();
        return;
      }
      chapters.forEach((chapter) => {
        const segment = document.createElement("span");
        const fill = document.createElement("span");
        const segmentDuration = Math.max(chapter.end - chapter.start, 0.01);
        segment.className = "chapter";
        fill.className = "fill";
        segment.style.setProperty("--chapter-grow", String(segmentDuration));
        segment.append(fill);
        chapterTrack.append(segment);
        segmentParts.push({ ...chapter, element: segment, fill });
      });
      updateTimeline();
    }

    function syncVideoRatio() {
      const { videoWidth: width, videoHeight: height } = video;
      if (!width || !height) return;
      root.style.setProperty("--video-ratio", `${width} / ${height}`);
      root.style.setProperty("--video-ratio-number", String(width / height));
    }

    function hasReadyFrame() {
      return Boolean(video.readyState >= 2 && video.videoWidth && video.videoHeight);
    }

    function syncMediaReadyState() {
      const isReady = hasReadyFrame();
      const isLoading = !isReady;
      if (video.readyState >= 1) syncVideoRatio();
      root.classList.toggle("is-media-ready", isReady);
      root.classList.toggle("is-loading", isLoading);
      root.setAttribute("aria-busy", String(isLoading));
      return isReady;
    }

    function getChapterAt(time: number) {
      for (let i = chapters.length - 1; i >= 0; i -= 1) {
        if (time >= chapters[i].start) return chapters[i];
      }
      return chapters[0] || { title: "", start: 0, end: getDuration() };
    }

    function getVisualProgressPercent(time: number) {
      const duration = getDuration();
      const trackRect = chapterTrack.getBoundingClientRect();
      const fallback = duration ? (time / duration) * 100 : 0;
      if (!duration || !trackRect.width || !segmentParts.length) return fallback;
      const segment = segmentParts.find((part, index) => {
        const isLast = index === segmentParts.length - 1;
        return time >= part.start && (time < part.end || isLast);
      }) || segmentParts[0];
      const segmentRect = segment.element?.getBoundingClientRect();
      if (!segmentRect?.width) return fallback;
      const segmentDuration = Math.max(segment.end - segment.start, 0.01);
      const segmentProgress = clamp((time - segment.start) / segmentDuration, 0, 1);
      const x = segmentRect.left - trackRect.left + segmentRect.width * segmentProgress;
      return clamp((x / trackRect.width) * 100, 0, 100);
    }

    function updateTimeline(time?: number) {
      const duration = getDuration();
      const renderTime = time ?? video.currentTime;
      const current = clamp(renderTime || 0, 0, duration || 0);
      const percent = getVisualProgressPercent(current);
      scrubber.style.setProperty("--scrubber-left", `${percent}%`);
      segmentParts.forEach((segment) => {
        const segmentDuration = Math.max(segment.end - segment.start, 0.01);
        const segmentPercent = clamp(((current - segment.start) / segmentDuration) * 100, 0, 100);
        segment.fill.style.setProperty("--chapter-progress", `${segmentPercent}%`);
      });
      if (currentTimeNode) currentTimeNode.textContent = formatTime(current);
      if (durationNode) durationNode.textContent = formatTime(duration);
      timeline.setAttribute("aria-valuemax", String(Math.floor(duration || 0)));
      timeline.setAttribute("aria-valuenow", String(Math.floor(current)));
      timeline.setAttribute("aria-valuetext", `${formatTime(current)} of ${formatTime(duration)}`);
    }

    function syncPlayState() {
      const isPlaying = isVideoPlaying();
      root.classList.toggle("is-playing", isPlaying);
      morphPlayIcon(isPlaying);
      playButton.setAttribute("aria-label", isPlaying ? "Pause video" : "Play video");
      centerButton.setAttribute("aria-label", isPlaying ? "Pause video" : "Play video");
    }

    function syncVolumeState() {
      const volume = video.muted ? 0 : video.volume;
      const isMuted = video.muted || video.volume === 0;
      const volumeClass = volume <= 0.33 ? "is-volume-low" : volume <= 0.66 ? "is-volume-mid" : "is-volume-high";
      if (!video.muted && video.volume > 0) lastVolume = video.volume;
      root.classList.remove(...volumeClasses);
      root.classList.toggle("is-muted", isMuted);
      if (!isMuted) root.classList.add(volumeClass);
      muteButton.setAttribute("aria-label", isMuted ? "Unmute video" : "Mute video");
      volumeInput.value = String(volume);
      volumeInput.style.setProperty("--volume-percent", `${volume * 100}%`);
    }

    function syncFullscreenState() {
      const isFullscreen = document.fullscreenElement === shell;
      root.classList.toggle("is-fullscreen", isFullscreen);
      fullscreenButton.setAttribute("aria-label", isFullscreen ? "Exit fullscreen" : "Enter fullscreen");
    }

    function supportsPictureInPicture() {
      const supportsStandard = document.pictureInPictureEnabled && typeof video.requestPictureInPicture === "function";
      const supportsWebkit = typeof webkitVideo.webkitSetPresentationMode === "function"
        && typeof webkitVideo.webkitSupportsPresentationMode === "function"
        && webkitVideo.webkitSupportsPresentationMode("picture-in-picture");
      return supportsStandard || supportsWebkit;
    }

    function isPictureInPicture() {
      return document.pictureInPictureElement === video || webkitVideo.webkitPresentationMode === "picture-in-picture";
    }

    function syncPictureInPictureState() {
      const isSupported = supportsPictureInPicture();
      const isActive = isPictureInPicture();
      pipButton.disabled = !isSupported;
      pipButton.setAttribute("aria-disabled", String(!isSupported));
      pipButton.setAttribute("aria-label", isActive ? "Exit picture in picture" : "Enter picture in picture");
      root.classList.toggle("is-pip", isActive);
    }

    function closeSpeedMenu() {
      speedMenu.hidden = true;
      speedButton.setAttribute("aria-expanded", "false");
    }

    function openSpeedMenu() {
      speedMenu.hidden = false;
      speedButton.setAttribute("aria-expanded", "true");
    }

    function toggleSpeedMenu() {
      if (speedMenu.hidden) openSpeedMenu(); else closeSpeedMenu();
    }

    function syncSpeedState(speed = video.playbackRate) {
      const nextSpeed = parseSpeed(speed) || 1;
      currentSpeed = nextSpeed;
      setPlaybackSpeed(nextSpeed, { includeDefault: true });
      syncSpeedOptions(nextSpeed);
    }

    function syncSpeedOptions(speed: number) {
      speedLabel.textContent = formatSpeed(speed);
      speedOptions.forEach((option) => {
        const optionSpeed = parseSpeed(option.getAttribute("data-speed") || "");
        const isActive = optionSpeed === speed;
        option.classList.toggle("is-active", isActive);
        option.setAttribute("aria-pressed", String(isActive));
      });
    }

    async function changePlaybackSpeed(speed: number) {
      const nextSpeed = parseSpeed(speed);
      if (!nextSpeed) return;
      const wasPlaying = isVideoPlaying();
      const duration = getDuration();
      const currentTime = Number.isFinite(video.currentTime) ? video.currentTime : 0;
      const restoreTime = duration ? clamp(currentTime + 0.001, 0, Math.max(duration - 0.001, 0)) : currentTime;
      if (wasPlaying) video.pause();
      currentSpeed = nextSpeed;
      setPlaybackSpeed(nextSpeed);
      syncSpeedOptions(nextSpeed);
      if (Number.isFinite(restoreTime)) {
        try { video.currentTime = restoreTime; } catch {}
        updateTimeline(currentTime);
      }
      if (wasPlaying) { try { await video.play(); } catch { syncPlayState(); } }
    }

    function clearPulse() {
      pulse.classList.remove("show-play", "show-pause");
    }

    function showPulse(type: "play" | "pause") {
      clearPulse();
      void pulse.offsetWidth;
      pulse.classList.add(type === "pause" ? "show-pause" : "show-play");
    }

    async function togglePlay({ showFeedback = false } = {}) {
      if (video.paused || video.ended) {
        if (showFeedback) showPulse("play");
        try { await video.play(); } catch { syncPlayState(); }
      } else {
        if (showFeedback) showPulse("pause");
        video.pause();
      }
    }

    function onStageClick(event: Event) {
      const interactive = (event.target as HTMLElement).closest?.("button, input, .controls, [data-media-timeline]");
      if (interactive) return;
      showPulse("play");
      togglePlay().catch(syncPlayState);
    }

    async function togglePictureInPicture() {
      if (!supportsPictureInPicture()) return;
      if (document.pictureInPictureElement === video) { await document.exitPictureInPicture(); return; }
      if (document.pictureInPictureElement) { await document.exitPictureInPicture(); }
      if (document.pictureInPictureEnabled && typeof video.requestPictureInPicture === "function") {
        await video.requestPictureInPicture(); return;
      }
      if (typeof webkitVideo.webkitSetPresentationMode === "function") {
        webkitVideo.webkitSetPresentationMode(webkitVideo.webkitPresentationMode === "picture-in-picture" ? "inline" : "picture-in-picture");
      }
    }

    function toggleMute() {
      if (video.muted || video.volume === 0) {
        video.muted = false;
        video.volume = lastVolume || 0.8;
      } else { video.muted = true; }
      syncVolumeState();
    }

    function seekTo(time: number) {
      const duration = getDuration();
      if (!duration) return;
      video.currentTime = clamp(time, 0, duration);
      updateTimeline(video.currentTime);
    }

    function getTimelinePoint(event: PointerEvent) {
      const duration = getDuration();
      const rect = timeline.getBoundingClientRect();
      const x = clamp(event.clientX - rect.left, 0, rect.width);
      const percent = rect.width ? x / rect.width : 0;
      return { x, percent, time: duration * percent };
    }

    function markPreviewFallback() {
      root.classList.add("is-preview-fallback");
    }

    function setHoveredChapter(time: number) {
      const activeSegment = segmentParts.find((part, index) => {
        const isLast = index === segmentParts.length - 1;
        return time >= part.start && (time < part.end || isLast);
      }) || null;
      segmentParts.forEach((part) => { part.element.classList.toggle("is-hovered", part === activeSegment); });
    }

    function clearHoveredChapter() {
      segmentParts.forEach((part) => { part.element.classList.remove("is-hovered"); });
    }

    function updatePreviewVideo(time: number) {
      if (!previewVideo || !Number.isFinite(time)) return;
      if (previewVideo.readyState < 1) return;
      cancelAnimationFrame(previewFrame);
      previewFrame = requestAnimationFrame(() => {
        try {
          previewVideo.pause();
          if (Math.abs(previewVideo.currentTime - time) > 0.12) previewVideo.currentTime = time;
        } catch { markPreviewFallback(); }
      });
    }

    function showPreview(event: PointerEvent, time: number) {
      const duration = getDuration();
      if (!duration) return;
      const timelineRect = timeline.getBoundingClientRect();
      const wrapRect = (timeline.parentElement as HTMLElement).getBoundingClientRect();
      const previewWidth = previewCard?.offsetWidth || 236;
      const left = clamp(event.clientX - wrapRect.left, previewWidth / 2, wrapRect.width - previewWidth / 2);
      const chapter = getChapterAt(time);
      setHoveredChapter(time);
      if (previewCard) previewCard.style.left = `${left}px`;
      if (previewTimeNode) previewTimeNode.textContent = formatTime(time);
      if (previewTitleNode) previewTitleNode.textContent = chapter.title;
      if (previewCard) previewCard.classList.toggle("has-title", Boolean(chapter.title.trim()));
      root.classList.add("has-preview");
      updatePreviewVideo(clamp(time, 0, duration));
      if (timelineRect.width) {
        timeline.style.setProperty("--preview-percent", `${((event.clientX - timelineRect.left) / timelineRect.width) * 100}%`);
      }
    }

    function hidePreview() {
      root.classList.remove("has-preview");
      clearHoveredChapter();
    }

    function onTimelineKeydown(event: KeyboardEvent) {
      const duration = getDuration();
      if (!duration) return;
      const seekSmall = 5;
      const seekLarge = 15;
      let nextTime: number | null = null;
      if (event.key === "ArrowLeft") nextTime = video.currentTime - seekSmall;
      if (event.key === "ArrowRight") nextTime = video.currentTime + seekSmall;
      if (event.key === "ArrowDown") nextTime = video.currentTime - seekLarge;
      if (event.key === "ArrowUp") nextTime = video.currentTime + seekLarge;
      if (event.key === "Home") nextTime = 0;
      if (event.key === "End") nextTime = duration;
      if (nextTime !== null) { event.preventDefault(); seekTo(nextTime); }
    }

    function startScrub(event: PointerEvent) {
      const duration = getDuration();
      if (!duration) return;
      const point = getTimelinePoint(event);
      let activePointerId: number | null = event.pointerId;
      let isDragging = true;
      let pendingScrubTime: number | null = point.time;
      let resumeAfterScrub = isVideoPlaying();
      if (resumeAfterScrub) video.pause();
      root.classList.add("is-scrubbing");
      timeline.setPointerCapture?.(event.pointerId);
      updateTimeline(point.time);
      showPreview(event, point.time);
      event.preventDefault();

      function moveScrub(moveEvent: PointerEvent) {
        if (!duration) return;
        if (moveEvent.pointerType === "touch" && !isDragging) return;
        const p = getTimelinePoint(moveEvent);
        if (isDragging) {
          if (moveEvent.pointerId !== activePointerId) return;
          pendingScrubTime = p.time;
          updateTimeline(p.time);
        }
        showPreview(moveEvent, p.time);
      }

      function endScrub(endEvent: PointerEvent) {
        if (!isDragging && pendingScrubTime === null) return;
        if (activePointerId !== null && endEvent.pointerId !== activePointerId) return;
        const commitTime = pendingScrubTime;
        const shouldResume = resumeAfterScrub;
        isDragging = false;
        activePointerId = null;
        pendingScrubTime = null;
        resumeAfterScrub = false;
        root.classList.remove("is-scrubbing");
        if (commitTime !== null) seekTo(commitTime);
        if (endEvent.pointerType === "touch") {
          root.classList.remove("has-preview");
          clearHoveredChapter();
          if (shouldResume) video.play().catch(syncPlayState);
          return;
        }
        if (shouldResume) video.play().catch(syncPlayState);
      }

      timeline.addEventListener("pointermove", moveScrub, { signal });
      timeline.addEventListener("pointerup", endScrub, { signal });
      timeline.addEventListener("pointercancel", endScrub, { signal });
      timeline.addEventListener("lostpointercapture", endScrub, { signal });
    }

    function toggleFullscreen() {
      if (!shell) return;
      if (document.fullscreenElement === shell) { document.exitFullscreen(); return; }
      if (shell.requestFullscreen) { shell.requestFullscreen(); return; }
      if (webkitVideo.webkitEnterFullscreen) webkitVideo.webkitEnterFullscreen();
    }

    const controller = new AbortController();
    const { signal } = controller;

    loadMedia();

    video.addEventListener("loadedmetadata", () => {
      setPlaybackSpeed(currentSpeed, { includeDefault: true });
      syncVideoRatio();
      syncMediaReadyState();
      renderChapters();
    }, { signal });
    video.addEventListener("loadeddata", syncMediaReadyState, { signal });
    video.addEventListener("canplay", syncMediaReadyState, { signal });
    video.addEventListener("durationchange", renderChapters, { signal });
    video.addEventListener("timeupdate", () => updateTimeline(), { signal });
    video.addEventListener("play", syncPlayState, { signal });
    video.addEventListener("pause", syncPlayState, { signal });
    video.addEventListener("ended", syncPlayState, { signal });
    video.addEventListener("volumechange", syncVolumeState, { signal });
    video.addEventListener("enterpictureinpicture", syncPictureInPictureState, { signal });
    video.addEventListener("leavepictureinpicture", syncPictureInPictureState, { signal });
    video.addEventListener("webkitpresentationmodechanged", syncPictureInPictureState, { signal });
    pulse.addEventListener("animationend", clearPulse, { signal });
    previewVideo.addEventListener("error", markPreviewFallback, { signal });

    playButton.addEventListener("click", () => togglePlay().catch(syncPlayState), { signal });
    centerButton.addEventListener("click", (event) => {
      event.stopPropagation();
      togglePlay().catch(syncPlayState);
    }, { signal });
    centerButton.addEventListener("pointerdown", (event) => event.stopPropagation(), { signal });
    muteButton.addEventListener("click", toggleMute, { signal });
    speedButton.addEventListener("click", toggleSpeedMenu, { signal });
    speedOptions.forEach((option) => {
      option.addEventListener("click", (event) => {
        event.preventDefault();
        event.stopPropagation();
        closeSpeedMenu();
        const speed = parseSpeed(option.getAttribute("data-speed") || "");
        if (speed) changePlaybackSpeed(speed).catch(syncPlayState);
      }, { signal });
    });
    pipButton.addEventListener("click", () => togglePictureInPicture().catch(syncPictureInPictureState), { signal });
    fullscreenButton.addEventListener("click", () => { toggleFullscreen(); syncFullscreenState(); }, { signal });

    volumeInput.addEventListener("input", () => {
      const volume = Number(volumeInput.value);
      video.volume = clamp(Number.isFinite(volume) ? volume : 1, 0, 1);
      video.muted = video.volume === 0;
      syncVolumeState();
    }, { signal });

    stage.addEventListener("click", onStageClick, { signal });
    timeline.addEventListener("pointerdown", startScrub, { signal });
    timeline.addEventListener("keydown", onTimelineKeydown, { signal });

    window.addEventListener("resize", () => updateTimeline(), { signal });

    syncSpeedState(currentSpeed);
    if (video.readyState >= 1) { syncVideoRatio(); renderChapters(); } else { updateTimeline(); }
    syncMediaReadyState();
    syncPlayState();
    syncVolumeState();
    syncFullscreenState();
    syncPictureInPictureState();
  });
}
