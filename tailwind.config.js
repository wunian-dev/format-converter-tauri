/** @type {import('tailwindcss').Config} */
export default {
  darkMode: ["class"],
  content: ["./index.html", "./src/**/*.{ts,tsx}"],
  theme: {
    extend: {
      colors: {
        ground: "#EDEAE4",
        paper: "#F7F5F1",
        ink: {
          DEFAULT: "#1E2124",
          soft: "#3B4045",
          mute: "#79818A",
        },
        charcoal: {
          DEFAULT: "#24262A",
          2: "#2E3135",
          3: "#3A3F45",
          4: "#4A5057",
        },
        lime: {
          DEFAULT: "#D6F94A",
          deep: "#BEE22C",
          soft: "#EAF9A9",
        },
        mist: {
          DEFAULT: "#E7EDF7",
          2: "#DCE5F2",
        },
        line: "rgba(30, 33, 36, 0.09)",
      },
      fontFamily: {
        sans: [
          "ui-sans-serif",
          "Segoe UI Variable Display",
          "Segoe UI",
          "Microsoft YaHei UI",
          "PingFang SC",
          "Hiragino Sans GB",
          "system-ui",
          "sans-serif",
        ],
      },
      borderRadius: {
        card: "26px",
        panel: "32px",
      },
      boxShadow: {
        float: "0 1px 2px rgba(23, 26, 29, 0.04), 0 18px 40px -18px rgba(23, 26, 29, 0.28)",
        lift: "0 1px 1px rgba(23, 26, 29, 0.05), 0 8px 18px -10px rgba(23, 26, 29, 0.22)",
        inner: "inset 0 1px 0 rgba(255, 255, 255, 0.55)",
      },
      transitionTimingFunction: {
        swift: "cubic-bezier(0.22, 1, 0.36, 1)",
      },
      keyframes: {
        breathe: {
          "0%, 100%": { opacity: "0.55", transform: "scale(0.98)" },
          "50%": { opacity: "1", transform: "scale(1)" },
        },
        drift: {
          "0%": { transform: "translate3d(0,0,0)" },
          "50%": { transform: "translate3d(0,-6px,0)" },
          "100%": { transform: "translate3d(0,0,0)" },
        },
        shimmer: {
          "0%": { backgroundPosition: "-120% 0" },
          "100%": { backgroundPosition: "220% 0" },
        },
      },
      animation: {
        breathe: "breathe 3.2s ease-in-out infinite",
        drift: "drift 6s ease-in-out infinite",
        shimmer: "shimmer 2.4s linear infinite",
      },
    },
  },
  plugins: [],
};
