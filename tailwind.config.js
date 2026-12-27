/** @type {import('tailwindcss').Config} */
export default {
  content: ["./index.html", "./src/**/*.{js,ts,jsx,tsx}"],
  theme: {
    extend: {
      colors: {
        bg: "#0B0D12",
        sidebar: "#11141C",
        card: "#171B25",
        "card-hover": "#1E2330",
        border: "#232838",
        accent: "#8B5CF6",
        "accent-hover": "#7C3AED",
        "accent-bright": "#A855F7",
        secondary: "#3B82F6",
        "secondary-bright": "#60A5FA",
      },
      fontFamily: {
        sans: ["Inter", "Segoe UI", "system-ui", "-apple-system", "sans-serif"],
      },
      boxShadow: {
        glow: "0 0 24px -4px rgba(139, 92, 246, 0.45)",
        "glow-blue": "0 0 24px -4px rgba(59, 130, 246, 0.4)",
        "glow-danger": "0 0 20px -4px rgba(239, 68, 68, 0.45)",
      },
    },
  },
  plugins: [],
};
