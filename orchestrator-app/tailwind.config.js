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
      },
      animation: {
        'gradient-shift': 'gradient-shift 8s ease infinite',
        'float-slow': 'float-slow 6s ease-in-out infinite',
        'pulse-glow': 'pulse-glow 4s cubic-bezier(0.4, 0, 0.6, 1) infinite',
      },
      keyframes: {
        'gradient-shift': {
          '0%, 100%': {
            'background-size': '200% 200%',
            'background-position': 'left center'
          },
          '50%': {
            'background-size': '200% 200%',
            'background-position': 'right center'
          },
        },
        'float-slow': {
          '0%, 100%': { transform: 'translateY(0px)' },
          '50%': { transform: 'translateY(-8px)' },
        },
        'pulse-glow': {
          '0%, 100%': { opacity: '0.4', transform: 'scale(1)' },
          '50%': { opacity: '0.8', transform: 'scale(1.05)' },
        }
      }
    }
  },
  plugins: [],
}

