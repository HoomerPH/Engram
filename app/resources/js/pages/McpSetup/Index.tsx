import { Head } from '@inertiajs/react';
import { useState } from 'react';

import AppShell from '../../layouts/app-shell';

interface Tool {
    name: string;
    description: string;
}

interface AppFiles {
    home: string;
    env_file: string;
    database_path: string;
    database_exists: boolean;
    logs_dir: string;
    vault_path: string;
    public_dir: string;
    migrations_dir: string;
    views_dir: string;
}

interface ProjectInfo {
    slug: string;
    engram_home: string;
    registry_path: string;
    projects: { slug: string; port: number; repo_path: string | null }[];
}

interface Harness {
    id: string;
    name: string;
    transport: string;
    config_path: string;
    steps: string[];
    snippet: string;
}

function CopyButton({ text, label }: { text: string; label: string }) {
    const [copied, setCopied] = useState(false);

    const copy = async () => {
        try {
            await navigator.clipboard.writeText(text);
        } catch {
            const area = document.createElement('textarea');
            area.value = text;
            document.body.appendChild(area);
            area.select();
            document.execCommand('copy');
            area.remove();
        }
        setCopied(true);
        window.setTimeout(() => setCopied(false), 2000);
    };

    return (
        <button
            type="button"
            onClick={() => void copy()}
            aria-label={label}
            className="h-7 shrink-0 rounded-[6px] border border-line bg-raised px-2 text-[12px] text-ink/70 transition-colors hover:text-navy"
        >
            {copied ? 'Copied' : 'Copy'}
        </button>
    );
}

function SnippetBlock({ snippet, label }: { snippet: string; label: string }) {
    return (
        <div className="relative mt-3">
            <div className="absolute top-2 right-2">
                <CopyButton text={snippet} label={label} />
            </div>
            <pre className="overflow-x-auto rounded-[8px] bg-navy p-4 font-mono text-[12px] leading-relaxed text-paper">
                {snippet}
            </pre>
        </div>
    );
}

export default function Index({
    mcp_url,
    tools,
    harnesses,
    files,
    project,
}: {
    mcp_url: string;
    tools: Tool[];
    harnesses: Harness[];
    files: AppFiles;
    project: ProjectInfo;
}) {

    const fileRows = [
        { label: 'Server home (install dir)', value: files.home },
        { label: 'Config (.env) - contains APP_KEY, keep secret', value: files.env_file },
        { label: files.database_exists ? 'Database (SQLite)' : 'Database (SQLite, created on first run)', value: files.database_path },
        { label: 'Logs', value: files.logs_dir },
        { label: 'Vault (markdown notes)', value: files.vault_path },
        { label: 'Frontend assets', value: files.public_dir },
        { label: 'Migrations', value: files.migrations_dir },
        { label: 'Views', value: files.views_dir },
    ];
    return (
        <AppShell>
            <Head title="MCP Setup" />
            <div className="mx-auto max-w-[900px] px-8 py-10">
                <h1 className="font-serif text-[26px] font-medium text-navy">MCP Setup</h1>
                <p className="mt-1 text-[13px] text-ink/50">
                    Connect coding agents to this instance. Each project has its own Engram instance (own port,
                    vault and database); register the repo once with engram project:init and its harness configs
                    point here - agents in other repos use their own instances.
                </p>

                <div className="mt-6 rounded-[10px] border border-line bg-paper/50 p-4">
                    <div className="flex flex-wrap items-start justify-between gap-3">
                        <div className="min-w-0">
                            <p className="text-[11px] uppercase tracking-[0.1em] text-ink/50">Server endpoint</p>
                            <p data-testid="mcp-endpoint" className="mt-1 truncate font-mono text-[13px] text-navy">
                                {mcp_url}
                            </p>
                            <p className="mt-1 text-[12px] text-ink/50">
                                {'This instance: '}
                                <span className="font-mono text-navy">{project.slug || 'single-instance (dev)'}</span>
                                {' - registry: '}
                                <span className="font-mono text-navy">{project.registry_path}</span>
                            </p>
                            <p className="mt-2 text-[12px] text-ink/50">
                                {'Engram runs one instance per project (own port, vault and database, all under '}{' '}
                                <span className="font-mono text-navy">{project.engram_home}</span>
                                {'). Ports are assigned by '}{' '}
                                <span className="font-mono text-navy">{'engram project:init <slug>'}</span>
                                {' and stored in the registry; the tray supervisor starts every registered project at login. Agent configs belong in each repo - there is intentionally no global endpoint.'}
                            </p>
                            {project.projects.length > 0 ? (
                                <div className="mt-3 space-y-1" data-testid="project-list">
                                    {project.projects.map((entry) => (
                                        <p key={entry.slug} className="font-mono text-[12px] text-ink/70">
                                            {entry.slug} - port {entry.port}
                                            {entry.repo_path ? ' - ' + entry.repo_path : ''}
                                        </p>
                                    ))}
                                </div>
                            ) : null}
                        </div>
                        <CopyButton text={mcp_url} label="Copy MCP endpoint URL" />
                    </div>
                    <div className="mt-4 flex flex-wrap gap-1.5" data-testid="mcp-tools">
                        {tools.map((tool) => (
                            <span
                                key={tool.name}
                                title={tool.description}
                                className="rounded-full bg-cyan/40 px-2 py-0.5 font-mono text-[11px] text-navy"
                            >
                                {tool.name}
                            </span>
                        ))}
                    </div>
                </div>

                <div className="mt-6 rounded-[10px] border border-line bg-paper/50 p-4" data-testid="app-files">
                    <p className="text-[11px] uppercase tracking-[0.1em] text-ink/50">
                        App files - inspect and customize
                    </p>
                    <p className="mt-1 text-[12px] text-ink/50">
                        Everything below is a plain path on this machine. Filesystem-capable agents (e.g.
                        Hermes) can read these locations directly, and the app_info MCP tool returns the same
                        paths (never secrets). Bundled files under public/ and database/ are overwritten on
                        upgrade; .env, storage/, and your vault persist.
                    </p>
                    {fileRows.map((row) => (
                        <div key={row.label} className="mt-3 flex items-start justify-between gap-3">
                            <div className="min-w-0">
                                <p className="text-[12px] text-ink/70">{row.label}</p>
                                <p className="truncate font-mono text-[12px] text-navy">{row.value}</p>
                            </div>
                            <CopyButton text={row.value} label={'Copy path: ' + row.label} />
                        </div>
                    ))}
                </div>

                <div className="mt-6 rounded-[10px] border border-line bg-paper/50 p-4">
                    <p className="text-[11px] uppercase tracking-[0.1em] text-ink/50">
                        Quick setup (writes/merges every harness config)
                    </p>
                    <SnippetBlock
                        label="Copy setup commands"
                        snippet={
                            '# Windows (PowerShell)\nscripts\\setup-mcp.ps1\n\n# macOS / Linux\nbash scripts/setup-mcp.sh all\n\n# Direct\npython scripts/mcp_setup.py --url <endpoint above>'
                        }
                    />
                    <p className="mt-2 text-[12px] text-ink/50">
                        For this repo, engram project:init (or Register Project in the tray) writes the per-repo
                        harness configs above. Global harness configs are intentionally untouched - remove any
                        existing global Engram entries with: python scripts/mcp_setup.py --clean-globals
                    </p>
                </div>

                <div className="mt-6 space-y-4">
                    {harnesses.map((harness) => (
                        <section
                            key={harness.id}
                            data-testid={'harness-' + harness.id}
                            className="rounded-[10px] border border-line bg-paper/50 p-4"
                        >
                            <div className="flex flex-wrap items-center justify-between gap-2">
                                <h2 className="font-serif text-[18px] font-medium text-navy">{harness.name}</h2>
                                <span className="rounded-full bg-cyan/40 px-2 py-0.5 text-[11px] text-navy">
                                    {harness.transport}
                                </span>
                            </div>
                            <p className="mt-1 font-mono text-[12px] text-ink/50">{harness.config_path}</p>
                            <ol className="mt-3 list-decimal space-y-1 pl-5 text-[13px] text-ink/80">
                                {harness.steps.map((step) => (
                                    <li key={step}>{step}</li>
                                ))}
                            </ol>
                            <SnippetBlock snippet={harness.snippet} label={'Copy config for ' + harness.name} />
                        </section>
                    ))}
                </div>

                <p className="mt-6 text-[13px] text-ink/50">
                    Verify in any harness by asking it to call <span className="font-mono text-navy">context</span>{' '}
                    with a task - a working reply includes your taste rules section. Full guide:{' '}
                    <span className="font-mono text-navy">docs/MCP-SETUP.md</span>
                </p>
            </div>
        </AppShell>
    );
}
