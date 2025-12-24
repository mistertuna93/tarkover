/** @type {import('tailwindcss').Config} */
module.exports = {
  content: ["./src/**/*.{rs,html,css}"],
  theme: {
    extend: {
      colors: {
        ui: {
          bg: {
            inactive: "#0B1107", // inactive primBG
            active: "#414A37",   // Active primBG
            sec: "#484E53",      // secBG
          },
          text: {
            primary: "#D3CC87",  // Text
            active: "#707059",   // ActiveText
          },
          accent: {
            1: "#DBDFE9",        // Accent 1
            2: "#DEB761",        // Accent 2
          },
        },
      },
      fontFamily: {
        nerd: ['NerdFont', 'sans-serif'],
      },
    },
  },
  plugins: [],
}