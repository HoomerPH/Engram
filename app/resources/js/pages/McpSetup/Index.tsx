import { Head } from '@inertiajs/react';
import { useState } from 'react';
import type { FormEvent } from 'react';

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
    host,
    port,
    tools,
    harnesses,
    files,
}: {
    mcp_url: string;
    host: string;
    port: number;
    tools: Tool[];
    harnesses: Harness[];
    files: AppFiles;
}) {
    const [hostInput, setHostInput] = useState(host === 'localhost' ? '127.0.0.1' : host);
    const [portInput, setPortInput] = useState(String(port));
    const [saving, setSaving] = useState(false);
    const [notice, setNotice] = useState<{ kind: 'ok' | 'error'; text: string } | null>(null);
    const [endpointOverride, setEndpointOverride] = useState<string | null>(null);
    const effectiveMcpUrl = endpointOverride ?? mcp_url;
    const withEndpoint = (snippet: string) => snippet.split(mcp_url).join(effectiveMcpUrl);

    const saveEndpoint = async (event: FormEvent) => {
        event.preventDefault();
        const portNumber = Number(portInput);
        if (!Number.isInteger(portNumber) || portNumber < 1024 || portNumber > 65535) {
            setNotice({ kind: 'error', text: 'Port must be an integer between 1024 and 65535.' });
            return;
        }
        setSaving(true);
        try {
            const response = await fetch('/api/settings/endpoint', {
                method: 'POST',
                headers: { 'Content-Type': 'application/json' },
                body: JSON.stringify({ port: portNumber, host: hostInput }),
            });
            const data = await response.json();
            if (data.ok) {
                setEndpointOverride(data.mcp_url);
                setNotice({
                    kind: 'ok',
                    text: 'Saved. Restart Engram to apply (quit the tray app or restart laravel dev), then regenerate agent configs with: python scripts/mcp_setup.py --harness all --url ' +
                        data.mcp_url,
                });
            } else {
                setNotice({ kind: 'error', text: data.error ?? 'Could not save endpoint.' });
            }
        } catch {
            setNotice({ kind: 'error', text: 'Request failed — is the server reachable?' });
        } finally {
            setSaving(false);
        }
    };

    const fileRows = [
        { label: 'Server home (install dir)', value: files.home },
        { label: 'Config (.env) — contains APP_KEY, keep secret', value: files.env_file },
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
                    Connect coding agents to this server. Any MCP client that can reach the endpoint below gets
                    the same tools the UI uses.
                </p>

                <div className="mt-6 rounded-[10px] border border-line bg-paper/50 p-4">
                    <div className="flex flex-wrap items-start justify-between gap-3">
                        <div className="min-w-0">
                            <p className="text-[11px] uppercase tracking-[0.1em] text-ink/50">Server endpoint</p>
                            <p data-testid="mcp-endpoint" className="mt-1 truncate font-mono text-[13px] text-navy">
                                {effectiveMcpUrl}
                            </p>
                            <p className="mt-1 text-[12px] text-ink/50">
                                Server is running (this page loaded from it). Localhost only, no auth — keep it
                                that way.
                            </p>
                            <form
                                onSubmit={(event) => void saveEndpoint(event)}
                                className="mt-4 flex flex-wrap items-end gap-2 border-t border-line pt-4"
                            >
                                <label className="text-[12px] text-ink/70">
                                    Host
                                    <select
                                        value={hostInput}
                                        onChange={(event) => setHostInput(event.target.value)}
                                        className="ml-2 h-8 rounded-[6px] border border-line bg-raised px-2 text-[13px] text-ink"
                                    >
                                        <option value="127.0.0.1">127.0.0.1</option>
                                    </select>
                                </label>
                                <label className="text-[12px] text-ink/70">
                                    Port
                                    <input
                                        type="number"
                                        min={1024}
                                        max={65535}
                                        value={portInput}
                                        onChange={(event) => setPortInput(event.target.value)}
                                        data-testid="endpoint-port"
                                        className="ml-2 h-8 w-24 rounded-[6px] border border-line bg-raised px-2 font-mono text-[13px] text-ink"
                                    />
                                </label>
                                <button
                                    type="submit"
                                    disabled={saving}
                                    data-testid="endpoint-save"
                                    className="h-8 rounded-[6px] bg-navy px-3 text-[13px] text-paper transition-opacity hover:opacity-90 disabled:opacity-50"
                                >
                                    {saving ? 'Saving…' : 'Save endpoint'}
                                </button>
                            </form>
                            <p className="mt-2 text-[12px] text-ink/50">
                                8000 is one of the busiest ports on dev machines (also 3000, 5173, 8080). Pick
                                something uncommon — saving checks the port is free and writes
                                SERVER_HOST/SERVER_PORT/APP_URL to .env; it takes effect on restart.
                                Binding the name localhost can end up IPv6-only on some systems, so the bind
                                stays on IPv4 loopback.
                            </p>
                            {notice ? (
                                <p
                                    role="status"
                                    className={
                                        notice.kind === 'ok'
                                            ? 'mt-3 rounded-[8px] border border-line bg-cyan/20 px-3 py-2 text-[13px] text-navy'
                                            : 'mt-3 rounded-[8px] border border-red-400 bg-red-500/10 px-3 py-2 text-[13px] text-ink'
                                    }
                                >
                                    {notice.text}
                                </p>
                            ) : null}
                        </div>
                        <CopyButton text={effectiveMcpUrl} label="Copy MCP endpoint URL" />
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
                        App files — inspect and customize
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
                            '# Windows (PowerShell)\nscripts\\setup-mcp.ps1\n\n# macOS / Linux\nbash scripts/setup-mcp.sh all\n\n# Direct\npython scripts/mcp_setup.py --harness all'
                        }
                    />
                    <p className="mt-2 text-[12px] text-ink/50">
                        Project configs are committed in this repo; the script also writes per-user configs for
                        Claude Desktop, Windsurf/Devin, Kilo VS Code, Hermes, and Codex. Add --dry-run to preview.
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
                            <SnippetBlock snippet={withEndpoint(harness.snippet)} label={'Copy config for ' + harness.name} />
                        </section>
                    ))}
                </div>

                <p className="mt-6 text-[13px] text-ink/50">
                    Verify in any harness by asking it to call <span className="font-mono text-navy">context</span>{' '}
                    with a task — a working reply includes your taste rules section. Full guide:{' '}
                    <span className="font-mono text-navy">docs/MCP-SETUP.md</span>
                </p>
            </div>
        </AppShell>
    );
}
