import { Head, router } from '@inertiajs/react';

import AppShell from '../../layouts/app-shell';

interface Note {
    id: number;
    path: string;
    title: string;
    deleted_at: string;
}

async function act(id: number, action: 'restore' | 'purge') {
    await fetch('/api/trash/' + id + '/' + action, { method: 'POST', headers: { Accept: 'application/json' } });
    router.reload();
}

export default function Index({ notes }: { notes: Note[] }) {
    return (
        <AppShell>
            <Head title="Trash" />
            <div className="mx-auto max-w-[760px] px-8 py-10">
                <h1 className="font-serif text-[26px] font-medium text-navy">Trash</h1>
                <p className="mt-1 text-[13px] text-ink/50">Rejected notes stay here until you restore or delete them for good.</p>

                {notes.length === 0 ? (
                    <div className="mt-10 rounded-[10px] border border-dashed border-line p-10 text-center">
                        <p className="font-serif text-[20px] text-navy">The trash is empty.</p>
                        <p className="mt-1 text-[13px] text-ink/50">Nothing was thrown away.</p>
                    </div>
                ) : (
                    <ul className="mt-6 space-y-3">
                        {notes.map((note) => (
                            <li key={note.id} className="rounded-[10px] border border-line bg-paper/50 p-4">
                                <div className="flex items-start justify-between gap-4">
                                    <div className="min-w-0">
                                        <p className="font-serif text-[18px] text-navy">{note.title}</p>
                                        <div className="mt-1 truncate font-mono text-[11px] text-ink/50">{note.path}</div>
                                    </div>
                                    <div className="flex shrink-0 gap-2">
                                        <button onClick={() => void act(note.id, 'restore')} className="rounded-[6px] bg-navy px-2.5 py-1 text-[12px] text-paper transition-opacity hover:opacity-90">
                                            Restore
                                        </button>
                                        <button onClick={() => void act(note.id, 'purge')} className="rounded-[6px] border border-line px-2.5 py-1 text-[12px] text-ink/70 transition-colors hover:border-navy hover:text-navy">
                                            Delete forever
                                        </button>
                                    </div>
                                </div>
                            </li>
                        ))}
                    </ul>
                )}
            </div>
        </AppShell>
    );
}
