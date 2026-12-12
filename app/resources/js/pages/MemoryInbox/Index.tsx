import { Head, router } from '@inertiajs/react';

import AppShell from '../../layouts/app-shell';

interface Note {
    id: number;
    path: string;
    title: string;
    updated_at: string;
}

async function act(id: number, action: 'approve' | 'reject') {
    await fetch('/api/memory-inbox/' + id + '/' + action, {
        method: 'POST',
        headers: { Accept: 'application/json' },
    });
    router.reload();
}

async function exportJson() {
    const response = await fetch('/api/memory/export', { headers: { Accept: 'application/json' } });
    const data = await response.json();
    const blob = new Blob([JSON.stringify(data, null, 2)], { type: 'application/json' });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement('a');
    anchor.href = url;
    anchor.download = 'engram-export.json';
    anchor.click();
    URL.revokeObjectURL(url);
}

async function exportVault() {
    await fetch('/api/memory/export/vault', { method: 'POST', headers: { Accept: 'application/json' } });
    router.reload();
}

export default function Index({ notes }: { notes: Note[] }) {
    return (
        <AppShell>
            <Head title="Note Inbox" />
            <div className="mx-auto max-w-[760px] px-8 py-10">
                <div className="flex items-start justify-between gap-4">
                    <h1 className="font-serif text-[26px] font-medium text-navy">Note Inbox</h1>
                    <div className="flex gap-2">
                        <button onClick={() => void exportJson()} className="rounded-[6px] border border-line px-2.5 py-1 text-[12px] text-ink/70 transition-colors hover:border-navy hover:text-navy">
                            Export JSON
                        </button>
                        <button onClick={() => void exportVault()} className="rounded-[6px] bg-navy px-2.5 py-1 text-[12px] text-paper transition-opacity hover:opacity-90">
                            Export to vault
                        </button>
                    </div>
                </div>
                <p className="mt-1 text-[13px] text-ink/50">
                    {notes.length === 0
                        ? 'Notes the agent wrote, waiting for review. Taste rules are reviewed on the Taste page.'
                        : notes.length + ' agent notes waiting for review. Taste rules are reviewed on the Taste page.'}
                </p>

                {notes.length === 0 ? (
                    <div className="mt-10 rounded-[10px] border border-dashed border-line p-10 text-center">
                        <p className="font-serif text-[20px] text-navy">Nothing to review.</p>
                        <p className="mt-1 text-[13px] text-ink/50">The agent owes you nothing.</p>
                    </div>
                ) : (
                    <ul className="mt-6 space-y-3">
                        {notes.map((note) => (
                            <li key={note.id} data-testid="inbox-row" className="rounded-[10px] border border-line bg-paper/50 p-4">
                                <div className="flex items-start justify-between gap-4">
                                    <div className="min-w-0">
                                        <a
                                            href={'/notes/' + note.id}
                                            className="font-serif text-[18px] text-navy hover:underline"
                                        >
                                            {note.title}
                                        </a>
                                        <div className="mt-1 truncate font-mono text-[11px] text-ink/50">{note.path}</div>
                                    </div>
                                    <div className="flex shrink-0 gap-2">
                                        <button
                                            onClick={() => void act(note.id, 'approve')}
                                            className="rounded-[6px] bg-navy px-2.5 py-1 text-[12px] text-paper transition-opacity hover:opacity-90"
                                        >
                                            Approve
                                        </button>
                                        <button
                                            onClick={() => void act(note.id, 'reject')}
                                            className="rounded-[6px] border border-line px-2.5 py-1 text-[12px] text-ink/70 transition-colors hover:border-navy hover:text-navy"
                                        >
                                            Reject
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
