// @ts-check
// The Taunus Linux documentation (docs.taunus-linux.org). Content: docs/ (Markdown).
import {themes as prismThemes} from 'prism-react-renderer';

const repo = 'https://github.com/taunus-linux/taunix';

/** @type {import('@docusaurus/types').Config} */
const config = {
  title: 'Taunus Linux',
  tagline: 'One Linux for touch screens and TVs, every pixel in Rust',
  favicon: 'img/favicon.png',
  future: {v4: true},
  url: 'https://docs.taunus-linux.org',
  baseUrl: '/',
  onBrokenLinks: 'throw',
  // .md is plain CommonMark (no JSX), .mdx is MDX
  markdown: {format: 'detect', hooks: {onBrokenMarkdownLinks: 'throw'}},
  i18n: {defaultLocale: 'en', locales: ['en']},
  presets: [
    [
      'classic',
      /** @type {import('@docusaurus/preset-classic').Options} */
      ({
        docs: {
          routeBasePath: '/',
          sidebarPath: './sidebars.js',
          editUrl: `${repo}/tree/main/web/docs/`,
        },
        blog: false,
        theme: {customCss: './src/css/custom.css'},
      }),
    ],
  ],
  themeConfig:
    /** @type {import('@docusaurus/preset-classic').ThemeConfig} */
    ({
      colorMode: {respectPrefersColorScheme: true},
      navbar: {
        title: 'Taunus Linux',
        logo: {alt: 'Taunus Linux', src: 'img/logo.png'},
        items: [
          {type: 'docSidebar', sidebarId: 'devices', position: 'left', label: 'Devices'},
          {type: 'docSidebar', sidebarId: 'user', position: 'left', label: 'User guide'},
          {type: 'docSidebar', sidebarId: 'developer', position: 'left', label: 'Developers'},
          {href: 'https://taunus-linux.org', label: 'Website', position: 'right'},
          {href: repo, label: 'GitHub', position: 'right'},
        ],
      },
      footer: {
        style: 'dark',
        links: [
          {title: 'Docs', items: [{label: 'Devices', to: '/devices'}, {label: 'User guide', to: '/user'}, {label: 'Developers', to: '/developer'}]},
          {title: 'Project', items: [{label: 'Website', href: 'https://taunus-linux.org'}, {label: 'GitHub', href: repo}]},
          {title: 'Built with', items: [{label: 'Slint', href: 'https://slint.dev'}, {label: 'Alpine Linux', href: 'https://alpinelinux.org'}]},
        ],
        copyright: `Copyright © ${new Date().getFullYear()} the Taunus Linux authors. GPL-3.0-or-later.`,
      },
      prism: {theme: prismThemes.github, darkTheme: prismThemes.dracula, additionalLanguages: ['rust', 'toml', 'bash', 'json']},
    }),
};

export default config;
