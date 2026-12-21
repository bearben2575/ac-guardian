interface BrandShieldProps {
  size?: number;
  className?: string;
}

export function BrandShield({ size = 28, className }: BrandShieldProps) {
  return (
    <svg
      width={size}
      height={size}
      viewBox="0 0 64 64"
      fill="none"
      className={className}
      aria-hidden="true"
    >
      <path
        d="M32 7L53 16.5V31.5C53 43.8 44.3 53.6 32 57C19.7 53.6 11 43.8 11 31.5V16.5L32 7Z"
        fill="var(--accent-soft)"
        stroke="var(--accent)"
        strokeWidth="3.2"
        strokeLinejoin="round"
      />
      <path
        d="M32 14L46.5 20.6V31.2C46.5 40.2 40.5 47.4 32 50.2C23.5 47.4 17.5 40.2 17.5 31.2V20.6L32 14Z"
        stroke="var(--cyber-secondary)"
        strokeOpacity="0.65"
        strokeWidth="1.5"
        strokeLinejoin="round"
      />
      <path
        d="M23 32.5L29.2 38.7L41.5 25.5"
        stroke="var(--cyber-secondary)"
        strokeWidth="3.8"
        strokeLinecap="round"
        strokeLinejoin="round"
      />
    </svg>
  );
}
