import * as fs from "fs";
import * as path from "path";

export interface ModuleAnchorData {
    anchors: Record<string, string>;
    splitLocales: string[];
}

export declare const data: ModuleAnchorData;

const DOCS_DIR = path.resolve(import.meta.dirname, "../..");
const MODULES_DIR = path.join(DOCS_DIR, "config/modules");

function slugify(text: string): string {
    return text
        .toLowerCase()
        .replace(/`/g, "")
        .replace(/[^\w\s-]/g, " ")
        .trim()
        .replace(/[\s_]+/g, "-")
        .replace(/-+/g, "-");
}

function collectMarkdownFiles(dir: string, prefix = ""): string[] {
    const entries = fs.readdirSync(dir, { withFileTypes: true });
    const files: string[] = [];

    for (const entry of entries) {
        const rel = prefix ? `${prefix}/${entry.name}` : entry.name;
        if (entry.isDirectory()) {
            files.push(...collectMarkdownFiles(path.join(dir, entry.name), rel));
        } else if (entry.isFile() && entry.name.endsWith(".md")) {
            files.push(rel);
        }
    }

    return files;
}

export default {
    watch: ["../../config/modules/**/*.md"],
    load(): ModuleAnchorData {
        const anchors: Record<string, string> = {};

        for (const relFile of collectMarkdownFiles(MODULES_DIR)) {
            const relPath = relFile.replace(/\.md$/, "");
            const content = fs.readFileSync(path.join(MODULES_DIR, relFile), "utf-8");

            // Map legacy H2 module heading anchor (now H1 on the module page)
            const h1Match = content.match(/^#\s+(.+)$/m);
            if (h1Match) {
                const headingSlug = slugify(h1Match[1].trim());
                if (headingSlug) {
                    anchors[headingSlug] = relPath;
                }
            }

            // Also map module filename stem (e.g., cmd_duration, git_branch)
            const stem = path.basename(relPath);
            if (!anchors[stem]) {
                anchors[stem] = relPath;
            }
            const hyphenStem = stem.replace(/_/g, "-");
            if (!anchors[hyphenStem]) {
                anchors[hyphenStem] = relPath;
            }

            // Map explicit sub-section anchors (e.g., {#battery-display})
            const subAnchorRegex = /^#{2,6}\s+.*\{#([a-z0-9-_]+)\}\s*$/gim;
            let match: RegExpExecArray | null;
            while ((match = subAnchorRegex.exec(content)) !== null) {
                const subAnchor = match[1].toLowerCase();
                if (!anchors[subAnchor]) {
                    anchors[subAnchor] = `${relPath}#${subAnchor}`;
                }
            }
        }

        const splitLocales = [""];
        for (const entry of fs.readdirSync(DOCS_DIR, { withFileTypes: true })) {
            if (
                entry.isDirectory()
                && /^[a-z]{2,3}-[A-Z]{2}$/.test(entry.name)
                && fs.existsSync(path.join(DOCS_DIR, entry.name, "config/modules"))
            ) {
                splitLocales.push(entry.name);
            }
        }

        return { anchors, splitLocales };
    },
};
