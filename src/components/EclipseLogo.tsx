export function EclipseLogo({ size = 34 }: { size?: number }) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 128 128"
      fill="none"
      aria-label="Eclipse Client logo"
      className="shrink-0"
    >
      <defs>
        <linearGradient
          id="ec-ring"
          x1="16"
          y1="16"
          x2="112"
          y2="112"
          gradientUnits="userSpaceOnUse"
        >
          <stop offset="0%" stopColor="#8b5cf6" />
          <stop offset="50%" stopColor="#3b82f6" />
          <stop offset="100%" stopColor="#06b6d4" />
        </linearGradient>
      </defs>
      <rect width="128" height="128" rx="28" fill="#0d111f" />
      <circle cx="64" cy="64" r="36" stroke="url(#ec-ring)" strokeWidth="9" />
      <circle cx="71" cy="60" r="29" fill="#0d111f" />
    </svg>
  );
}
