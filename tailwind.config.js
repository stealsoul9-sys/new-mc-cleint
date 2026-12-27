/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        eclipse: {
          bg: "#070912",
          surface: "#0d111f",
          card: "#12172a",
          border: "#1e2742",
          purple: "#8b5cf6",
          blue: "#3b82f6",
          cyan: "#06b6d4",
          text: "#e2e8f0",
          muted: "#94a3b8",
        },
      },
      fontFamily: {
        sans: ["Inter", "Segoe UI", "system-ui", "sans-serif"],
        mono: ["JetBrains Mono", "Consolas", "monospace"],
      },
    },
  },
  plugins: [],
};
