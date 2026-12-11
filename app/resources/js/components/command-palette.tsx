import { router } from '@inertiajs/react';
import { useEffect, useRef, useState } from 'react';

interface Note {
    id: number;
    title: string;
    path: string;
}

interface Props {
    open: boolean;
    onClose: () => void;
    theme: string;
    onCycleTheme: () => void;
    onNewNote: () => void;
}

export default function CommandPalette({ open, onClose, theme, onCycleTheme, onNewNote }: Props) {
    const [query, setQuery] = useState('');
    const [notes, setNotes] = useState<Note[]>([]);
    const [active, setActive] = useState(0);
    const input = useRef<HTMLInputElement>(null);

    useEffect(() => {
        if (!open) return;
        setQuery('');
        setActive(0);
        fetch('/api/notes', { headers: { Accept: 'application/json' } })
            .then((response) => response.json())
            .then((data) => setNotes(data.notes ?? []))
            .catch(() => setNotes([]));
        window.setTimeout(() => input.current?.focus(), 0);
    }, [open]);

    if (!open) return null;

    const q = query.toLowerCase();
    const noteItems = notes
        .filter((note) => note.title.toLowerCase().includes(q) || note.path.toLowerCase().includes(q))
        .slice(0, 6)
        .map((note) => ({
            key: 'note-' + note.id,
            label: note.title,
            hint: note.path,
            run: () => router.visit('/notes/' + note.id),
        }));

    const actions = [
        { key: 'new', label: 'New note', hint: 'Ctrl N', run: onNewNote },
        { key: 'notes', label: 'Go to Notes', hint: '/notes', run: () => router.visit('/notes') },
        { key: 'graph', label: 'Go to Graph', hint: '/graph', run: () => router.visit('/graph') },
        { key: 'taste', label: 'Go to Taste', hint: '/taste', run: () => router.visit('/taste') },
        { key: 'inbox', label: 'Go to Memory Inbox', hint: '/memory-inbox', run: () => router.visit('/memory-inbox') },
        { key: 'mcp', label: 'Go to MCP Setup', hint: '/mcp-setup', run: () => router.visit('/mcp-setup') },
        { key: 'trash', label: 'Go to Trash', hint: '/trash', run: () => router.visit('/trash') },
        { key: 'theme', label: 'Cycle theme', hint: theme, run: onCycleTheme },
    ].filter((action) => action.label.toLowerCase().includes(q));

    const items = [...noteItems, ...actions];

    const choose = (index: number) => {
        const item = items[index];
        if (!item) return;
        onClose();
        item.run();
    };

    return (
        <div className="fixed inset-0 z-50 flex items-start justify-center bg-black/30 pt-[18vh]" onClick={onClose}>
            <div
                className="w-full max-w-xl overflow-hidden rounded-[10px] border border-line bg-raised shadow-xl"
                onClick={(event) => event.stopPropagation()}
            >
                <input
                    ref={input}
                    value={query}
                    onChange={(event) => {
                        setQuery(event.target.value);
                        setActive(0);
                    }}
                    onKeyDown={(event) => {
                        if (event.key === 'Escape') onClose();
                        else if (event.key === 'ArrowDown') {
                            event.preventDefault();
                            setActive((index) => Math.min(index + 1, items.length - 1));
                        } else if (event.key === 'ArrowUp') {
                            event.preventDefault();
                            setActive((index) => Math.max(index - 1, 0));
                        } else if (event.key === 'Enter') choose(active);
                    }}
                    placeholder="Search notes, pages, actions..."
                    className="w-full border-b border-line bg-transparent px-4 py-3 text-[14px] text-ink outline-none placeholder:text-ink/40"
                />
                <ul className="max-h-[50vh] overflow-y-auto py-2">
                    {items.length === 0 ? (
                        <li className="px-4 py-3 text-[13px] text-ink/40">Nothing matches.</li>
                    ) : (
                        items.map((item, index) => (
                            <li key={item.key}>
                                <button
                                    onMouseEnter={() => setActive(index)}
                                    onClick={() => choose(index)}
                                    className={
                                        'flex w-full items-center justify-between px-4 py-2 text-left text-[13px] ' +
                                        (index === active ? 'bg-navy text-paper' : 'text-ink/80')
                                    }
                                >
                                    <span>{item.label}</span>
                                    <span className={'font-mono text-[11px] ' + (index === active ? 'text-paper/60' : 'text-ink/35')}>
                                        {item.hint}
                                    </span>
                                </button>
                            </li>
                        ))
                    )}
                </ul>
            </div>
        </div>
    );
}
