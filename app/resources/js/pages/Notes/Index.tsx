import { Head, Link } from '@inertiajs/react';

import AppShell from '../../layouts/app-shell';

interface Note {
    id: number;
    path: string;
    title: string;
    updated_at: string;
}

export default function Index({ notes, heading = 'Notes' }: { notes: Note[]; heading?: string }) {
    return (
        <AppShell>
            <Head title="Notes" />
            <div className="mx-auto max-w-[900px] px-8 py-10">
                <h1 className="font-serif text-[26px] font-medium text-navy">{heading}</h1>
                <p className="mt-1 text-[13px] text-ink/50">{notes.length} indexed notes in the vault.</p>

                {notes.length === 0 ? (
                    <p className="mt-10 text-[13px] text-ink/50">Your vault is quiet. Write the first note.</p>
                ) : (
                    <table data-testid="notes-table" className="mt-6 w-full text-left text-[13px]">
                        <thead className="border-b border-line text-[11px] uppercase tracking-[0.1em] text-ink/50">
                            <tr>
                                <th className="py-2 pr-4 font-medium">Title</th>
                                <th className="py-2 pr-4 font-medium">Path</th>
                                <th className="py-2 font-medium">Updated</th>
                            </tr>
                        </thead>
                        <tbody>
                            {notes.map((note) => (
                                <tr key={note.id} className="border-b border-line/60 transition-colors hover:bg-paper">
                                    <td className="py-3 pr-4">
                                        <Link href={'/notes/' + note.id} className="text-navy hover:underline">
                                            {note.title}
                                        </Link>
                                    </td>
                                    <td className="py-3 pr-4 font-mono text-[12px] text-ink/50">{note.path}</td>
                                    <td className="py-3 text-ink/50">{note.updated_at}</td>
                                </tr>
                            ))}
                        </tbody>
                    </table>
                )}
            </div>
        </AppShell>
    );
}
