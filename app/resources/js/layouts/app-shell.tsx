import { Link, router, usePage } from '@inertiajs/react';
import { useEffect, useState } from 'react';
import type { ReactNode } from 'react';

import CommandPalette from '../components/command-palette';

interface SharedProps {
    name: string;
    notes_count: number;
    inbox_count: number;
    unreviewed_count: number;
    taste_pending_count: number;
}

const THEMES = ['auto', 'light', 'dim', 'dark'] as const;
type Theme = (typeof THEMES)[number];

function NavItem({ label, href, count, active }: { label: string; href: string; count?: number; active: boolean }) {
    return (
        <Link
            href={href}
            className={
                'flex items-center justify-between rounded-[6px] px-3 py-1.5 text-[13px] transition-colors ' +
                (active ? 'bg-navy text-paper' : 'text-ink/80 hover:bg-paper hover:text-navy')
            }
        >
            <span>{label}</span>
            {count !== undefined && count > 0 ? (
                <span className={'rounded-full px-1.5 py-0.5 text-[11px] ' + (active ? 'bg-paper/20 text-paper' : 'bg-cyan/40 text-navy')}>
                    {count}
                </span>
            ) : null}
        </Link>
    );
}

export default function AppShell({ children, context }: { children: ReactNode; context?: ReactNode }) {
    const page = usePage();
    const shared = page.props as unknown as SharedProps;
    const url = page.url;

    const [paletteOpen, setPaletteOpen] = useState(false);
    const [sidebarOpen, setSidebarOpen] = useState(false);
    const [contextOpen, setContextOpen] = useState(true);
    const [theme, setTheme] = useState<Theme>(() => {
        if (typeof localStorage === 'undefined') return 'auto';
        const stored = localStorage.getItem('engram-theme') as Theme | null;
        return stored && THEMES.includes(stored) ? stored : 'auto';
    });

    useEffect(() => {
        if (theme === 'auto') document.documentElement.removeAttribute('data-theme');
        else document.documentElement.dataset.theme = theme;
        localStorage.setItem('engram-theme', theme);
    }, [theme]);

    const cycleTheme = () => setTheme((current) => THEMES[(THEMES.indexOf(current) + 1) % THEMES.length]);

    const createNote = async () => {
        const response = await fetch('/api/notes', {
            method: 'POST',
            headers: { 'Content-Type': 'application/json', Accept: 'application/json' },
            body: JSON.stringify({ title: 'Untitled note' }),
        });
        const data = await response.json();
        if (data.id) router.visit('/notes/' + data.id);
    };

    useEffect(() => {
        const handler = (event: KeyboardEvent) => {
            if (!(event.ctrlKey || event.metaKey)) return;
            const key = event.key.toLowerCase();
            if (key === 'k') {
                event.preventDefault();
                setPaletteOpen((open) => !open);
            } else if (key === 'n') {
                event.preventDefault();
                void createNote();
            } else if (key === 'b') {
                event.preventDefault();
                setContextOpen((open) => !open);
            }
        };
        window.addEventListener('keydown', handler);
        return () => window.removeEventListener('keydown', handler);
        // eslint-disable-next-line react-hooks/exhaustive-deps
    }, []);

    const items = [
        { label: 'Inbox', href: '/inbox', count: shared.inbox_count ?? 0 },
        { label: 'Notes', href: '/notes' },
        { label: 'Graph', href: '/graph' },
        { label: 'Taste', href: '/taste', count: shared.taste_pending_count ?? 0 },
        { label: 'Note Inbox', href: '/memory-inbox', count: shared.unreviewed_count ?? 0 },
        { label: 'MCP Setup', href: '/mcp-setup' },
        { label: 'Trash', href: '/trash' },
    ];

    return (
        <div className="flex h-dvh flex-col">
            <header className="flex h-[52px] shrink-0 items-center justify-between border-b border-line px-4">
                <div className="flex items-center gap-3">
                    <button
                        onClick={() => setSidebarOpen((open) => !open)}
                        className="flex h-8 w-8 items-center justify-center rounded-[6px] border border-line text-ink/60 lg:hidden"
                        aria-label="Toggle sidebar"
                    >
                        ≡
                    </button>
                    <Link href="/" className="font-serif text-[20px] font-medium tracking-tight text-navy">
                        Engram
                    </Link>
                    <span className="hidden text-[11px] uppercase tracking-[0.14em] text-blue sm:inline">local memory</span>
                </div>
                <div className="flex items-center gap-2">
                    <button
                        onClick={() => setPaletteOpen(true)}
                        className="flex h-8 w-40 items-center justify-between rounded-[6px] border border-line bg-raised px-3 text-[13px] text-ink/40 lg:w-72"
                    >
                        <span className="truncate">Search or jump to...</span>
                        <span className="font-mono text-[11px]">Ctrl K</span>
                    </button>
                    <button
                        onClick={cycleTheme}
                        className="inline-flex h-8 min-w-[64px] items-center justify-center rounded-[6px] border border-line px-2 text-[12px] leading-none capitalize text-ink/70 transition-colors hover:text-navy"
                        title="Theme: auto follows the system"
                    >
                        {theme}
                    </button>
                    <button
                        onClick={() => void createNote()}
                        className="h-8 rounded-[6px] bg-navy px-3 text-[13px] text-paper transition-opacity hover:opacity-90"
                    >
                        New note
                    </button>
                </div>
            </header>

            <div className="flex min-h-0 flex-1">
                <aside
                    className={
                        (sidebarOpen ? 'flex' : 'hidden') +
                        ' w-[248px] shrink-0 flex-col border-r border-line bg-paper lg:flex'
                    }
                >
                    <nav className="flex-1 space-y-0.5 p-3">
                        {items.map((item) => (
                            <NavItem
                                key={item.label}
                                label={item.label}
                                href={item.href}
                                count={item.count}
                                active={url === item.href || (item.href !== '/' && url.startsWith(item.href + '/'))}
                            />
                        ))}
                    </nav>
                    <div className="border-t border-line p-3 text-[12px] text-ink/50">v0.1 · local · no cloud</div>
                </aside>

                <main className="min-w-0 flex-1 overflow-y-auto bg-raised">{children}</main>

                {context && contextOpen ? (
                    <aside data-testid="context-panel" className="hidden w-[300px] shrink-0 overflow-y-auto border-l border-line xl:block">{context}</aside>
                ) : null}
            </div>

            <CommandPalette
                open={paletteOpen}
                onClose={() => setPaletteOpen(false)}
                theme={theme}
                onCycleTheme={cycleTheme}
                onNewNote={() => void createNote()}
            />
        </div>
    );
}
