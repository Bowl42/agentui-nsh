// A type-checked ts.Program over a project's library files, from its own
// tsconfig so its dependencies' types (React, primitives, the DOM) resolve.
import { readdirSync, statSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { ts, useTypeScriptFrom } from "./ts.ts";

export type Program = import("typescript").Program;
export type SourceFile = import("typescript").SourceFile;
export type Checker = import("typescript").TypeChecker;

export interface ProjectConfig {
  /** The project's directory. */
  root: string;
  /** Its tsconfig, relative to root (the one with `jsx` and `paths`). */
  tsconfig: string;
  /** Directories with library sources, relative to root. */
  include: string[];
  /** Path patterns (relative to root) that are not the library: stories, tests. */
  exclude: RegExp[];
  /** Root files to add (global declarations), relative to root. */
  extraRoots?: string[];
  /** Compiler option overrides. */
  options?: import("typescript").CompilerOptions;
}

export interface Project {
  config: ProjectConfig;
  program: Program;
  checker: Checker;
  root: string;
  /** The library's own files, sorted by path. */
  files: SourceFile[];
  rel(file: string): string;
}

export const defaultExclude = [/\.d\.ts$/, /\.(test|spec|stories)\.tsx?$/, /(^|\/)(__tests__|__mocks__)\//];

function walk(dir: string, out: string[]) {
  for (const name of readdirSync(dir).sort()) {
    if (name === "node_modules" || name.startsWith(".")) continue;
    const path = join(dir, name);
    if (statSync(path).isDirectory()) walk(path, out);
    else if (/\.(tsx?|jsx?)$/.test(name)) out.push(path);
  }
}

export function libraryFiles(config: ProjectConfig): string[] {
  const out: string[] = [];
  for (const dir of config.include) walk(join(config.root, dir), out);
  return out.filter((f) => {
    const rel = relative(config.root, f);
    return /\.tsx?$/.test(rel) && !config.exclude.some((re) => re.test(rel));
  });
}

export function createProject(config: ProjectConfig, files?: string[]): Project {
  useTypeScriptFrom(config.root);
  const path = join(config.root, config.tsconfig);
  const read = ts.readConfigFile(path, ts.sys.readFile);
  if (read.error) throw new Error(ts.flattenDiagnosticMessageText(read.error.messageText, "\n"));
  const parsed = ts.parseJsonConfigFileContent(read.config, ts.sys, dirname(path));
  const options = { ...parsed.options, noEmit: true, noUnusedLocals: false, noUnusedParameters: false, ...config.options };
  const roots = files ?? libraryFiles(config);
  const extra = (config.extraRoots ?? []).map((f) => join(config.root, f));
  const program = ts.createProgram([...extra, ...roots], options);
  const wanted = new Set(roots.map((f) => resolve(f)));
  return {
    config,
    program,
    checker: program.getTypeChecker(),
    root: config.root,
    files: program
      .getSourceFiles()
      .filter((f) => wanted.has(resolve(f.fileName)))
      .sort((a, b) => a.fileName.localeCompare(b.fileName)),
    rel: (file: string) => relative(config.root, file),
  };
}

/** Type errors in the library's files (the front end expects none). */
export function diagnostics(project: Project): string[] {
  const out: string[] = [];
  for (const f of project.files) {
    for (const d of [...project.program.getSyntacticDiagnostics(f), ...project.program.getSemanticDiagnostics(f)]) {
      const pos = d.file && d.start !== undefined ? d.file.getLineAndCharacterOfPosition(d.start) : undefined;
      out.push(
        `${project.rel(f.fileName)}${pos ? `:${pos.line + 1}:${pos.character + 1}` : ""}: ${ts.flattenDiagnosticMessageText(d.messageText, " ")}`,
      );
    }
  }
  return out;
}

export function lineCount(f: SourceFile): number {
  return f.getLineAndCharacterOfPosition(f.end).line + 1;
}
