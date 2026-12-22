// The guides, in the order the guides page lists them. `checked` is the day each was last read against
// the app (shown on the page and sent as the Article's dateModified); change it only after reading the
// guide again.
export const GUIDES = [
  {
    slug: "compress-video-for-discord",
    title: "How to compress a video for Discord",
    summary: "The bitrate that fits, the quick way in Sub20, and the FFmpeg command to do it by hand.",
    checked: "2026-11-17",
  },
  {
    slug: "file-too-large",
    title: "Discord file too large? What the limit is, and how to fit it",
    summary: "Discord's limits, what changed in August 2026, and three ways to get a clip under them.",
    checked: "2026-12-21",
  },
  {
    slug: "nvidia-instant-replay",
    title: "NVIDIA Instant Replay clip too big for Discord",
    summary: "How big the clips are, where the NVIDIA app saves them, and how to send one with your microphone in it.",
    checked: "2026-12-21",
  },
  {
    slug: "iphone-video",
    title: "Send an iPhone video on Discord",
    summary: "Why iPhone videos are big and won't always play in the chat, and how to fix both.",
    checked: "2026-11-15",
  },
  {
    slug: "hevc",
    title: "Does Discord support HEVC (H.265)? Yes, but not on every device",
    summary: "Why a video plays for some people and not others, and which format plays everywhere.",
    checked: "2026-12-21",
  },
] as const;
