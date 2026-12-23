// Sub20's website. Served from GitHub Pages under /Sub20 until the project
// has a domain of its own: then set SITE_URL to it and BASE to "/".
import { readdirSync, readFileSync, writeFileSync } from "node:fs";
import { fileURLToPath } from "node:url";
import { defineConfig } from "astro/config";
import sitemap from "@astrojs/sitemap";
// Vite's two minifiers. Neither is a dependency of the site's own: both come with Astro's Vite.
import { minifySync } from "vite";
import { transform } from "lightningcss";

/** The kit (public/assets) is never edited and Astro copies public/ as it is, so its copies in the build
 *  are minified here: half the bytes that hold up the first paint. Comments marked as licences stay, and
 *  so does LICENSE.txt beside them. */
const minifyKit = {
  name: "minify-kit",
  hooks: {
    "astro:build:done": ({ dir }) => {
      const kit = fileURLToPath(new URL("assets/", dir));
      for (const name of readdirSync(kit, { recursive: true })) {
        if (!/\.(css|js)$/.test(name)) continue;
        const code = readFileSync(kit + name);
        if (name.endsWith(".css")) {
          writeFileSync(kit + name, transform({ filename: name, code, minify: true }).code);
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
