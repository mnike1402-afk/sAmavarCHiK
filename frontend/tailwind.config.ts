import type { Config } from "tailwindcss";
import animate from "tailwindcss-animate";

const config: Config = {
  darkMode: ["class"],
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      fontFamily: {
        sans: ["'Segoe UI Variable'", "'Segoe UI'", "system-ui", "sans-serif"],
        mono: ["'Cascadia Mono'", "'Consolas'", "monospace"],
      },
      colors: {
        canvas: "var(--bg-canvas)",
        sidebar: "var(--bg-sidebar)",
        card: {
          DEFAULT: "var(--bg-card)",
          hover: "var(--bg-card-hover)",
        },
        subtle: "var(--bg-subtle)",
        border: {
          DEFAULT: "var(--border-subtle)",
          strong: "var(--border-strong)",
        },
        foreground: "var(--text-primary)",
        muted: {
          DEFAULT: "var(--bg-subtle)",
          foreground: "var(--text-muted)",
        },
        accent: {
          DEFAULT: "#F59E0B",
          hover: "#D97706",
          foreground: "#0B0D12",
          soft: "var(--accent-soft)",
          ink: "var(--accent-ink)",
        },
        safe: {
          DEFAULT: "#10B981",
          text: "var(--safe-text)",
          soft: "var(--safe-soft)",
        },
        danger: {
          DEFAULT: "#EF4444",
          fill: "#DC2626",
          text: "var(--danger-text)",
          soft: "var(--danger-soft)",
        },
      },
      borderRadius: {
        xl: "0.75rem",
        lg: "0.625rem",
        md: "0.5rem",
      },
    },
  },
  plugins: [animate],
};

export default config;
