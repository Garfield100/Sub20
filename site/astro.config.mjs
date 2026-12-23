// Sub20's website. Served from GitHub Pages under /Sub20 until the project
// has a domain of its own: then set SITE_URL to it and BASE to "/".
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { defineConfig } from "astro/config";
import sitemap from "@astrojs/sitemap";
// Vite's two minifiers. Neither is a dependency of the site's own: both come with Astro's Vite.
import { minifySync } from "vite";
import { Features, transform } from "lightningcss";

/** The kit (public/assets) is never edited and Astro copies public/ as it is, so its copies in the build
 *  are minified here: half the bytes that hold up the first paint. LICENSE.txt stays beside them, and so do
 *  licence comments (in CSS only a /*! at the top of a file; the kit has none today). Breakpoints keep
 *  their max-width form: shortened to (width<=639px), an iPhone before iOS 16.4 drops the rules. */
const minifyKit = {
  name: "minify-kit",
  hooks: {
    "astro:build:done": ({ dir }) => {
      const kit = fileURLToPath(new URL("assets/", dir));
      for (const name of readdirSync(kit, { recursive: true })) {
        if (!/\.(css|js)$/.test(name)) continue;
        const code = readFileSync(kit + name);
        if (name.endsWith(".css")) {
          writeFileSync(kit + name, transform({ filename: name, code, minify: true, include: Features.MediaRangeSyntax }).code);
        } else {
          const result = minifySync(name, code.toString(), { module: true, codegen: { legalComments: "inline" } });
          if (result.errors.length) throw new Error(`${name}: ${result.errors[0].message}`);
          writeFileSync(kit + name, result.code);
        }
      }
    },
  },
};

export default defineConfig({
  site: process.env.SITE_URL ?? "https://y4dd.github.io",
  base: process.env.BASE ?? "/Sub20",
  trailingSlash: "always",
  integrations: [sitemap(), minifyKit],
  // The changelog page reads ../CHANGELOG.md, outside this folder.
  vite: { server: { fs: { allow: [".."] } } },
});
