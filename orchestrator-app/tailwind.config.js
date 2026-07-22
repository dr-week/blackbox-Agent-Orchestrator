/** @type {import('tailwindcss').Config} */
export default {
  content: [
    "./index.html",
    "./src/**/*.{vue,js,ts,jsx,tsx}",
  ],
  theme: {
    extend: {
      colors: {
        synth: {
          dark: '#05040a',
          card: '#0b0914',
          cyan: '#00f0ff',
          neonBlue: '#2563eb',
          violet: '#8b5cf6',
          magenta: '#d946ef',
        }
      },
      boxShadow: {
        'deep-cyan': '0 0 50px -10px rgba(0, 240, 255, 0.35)',
        'deep-violet': '0 0 60px -10px rgba(139, 92, 246, 0.4)',
        'neon-pill': '0 0 20px 2px rgba(37, 99, 235, 0.8)',
      }
    }
  },
  plugins: [],
}

