import { Head, Link, router } from '@inertiajs/react';

import NoteEditor from '../../components/note-editor';
import AppShell from '../../layouts/app-shell';

interface Note {
    id: number;
    path: string;
    title: string;
    updated_at: string;
}

interface Tag {
    id: number;
    name: string;
}

interface Observation {
    id: number;
    content: string;
    created_at: string;
}

interface Props {
    note: Note | null;
    content: string;
    backlinks: Note[];
    outgoing: Note[];
    tags: Tag[];
    memories: Observation[];
}

function ContextSection({ title, children }: { title: string; children: React.ReactNode }) {
    return (
        <section className="border-b border-line p-4">
            <h2 className="mb-2 text-[11px] font-medium uppercase tracking-[0.12em] text-ink/50">{title}</h2>
            {children}
        </section>
    );
}

function NoteLinks({ notes, empty }: { notes: Note[]; empty: string }) {
    if (notes.length === 0) {
        return <p className="text-[12px] text-ink/40">{empty}</p>;
    }
    return (
        <ul className="space-y-1">
            {notes.map((note) => (
                <li key={note.id}>
                    <Link href={'/notes/' + note.id} className="text-[13px] text-blue hover:underline">
                        {note.title}
                    </Link>
                </li>
            ))}
        </ul>
    );
}

export default function Show({ note, content, backlinks, outgoing, tags, memories }: Props) {
    const context = note ? (
        <>
            <ContextSection title={'Backlinks (' + backlinks.length + ')'}>
                <NoteLinks notes={backlinks} empty="Nothing links here yet." />
            </ContextSection>
            <ContextSection title={'Outgoing (' + outgoing.length + ')'}>
                <NoteLinks notes={outgoing} empty="This note links nowhere." />
            </ContextSection>
            <ContextSection title="Tags">
                {tags.length === 0 ? (
                    <p className="text-[12px] text-ink/40">No tags.</p>
                ) : (
                    <div className="flex flex-wrap gap-1.5">
                        {tags.map((tag) => (
                            <span key={tag.id} className="rounded-[6px] bg-cyan/30 px-1.5 py-0.5 text-[11px] text-navy">
                                #{tag.name}
                            </span>
                        ))}
                    </div>
                )}
            </ContextSection>
            <ContextSection title={'Agent memory (' + memories.length + ')'}>
                {memories.length === 0 ? (
                    <p className="text-[12px] text-ink/40">Nothing remembered about this note yet.</p>
                ) : (
                    <ul className="space-y-2">
                        {memories.map((memory) => (
                            <li
                                key={memory.id}
                                className="flex items-start justify-between gap-2 text-[13px] leading-snug text-ink/80"
                            >
                                <span>
                                    <span className="mr-1 text-blue">·</span>
                                    {memory.content}
                                </span>
                                <button
                                    type="button"
                                    onClick={() => void deleteMemory(memory)}
                                    aria-label="Delete this memory"
                                    data-testid="memory-delete"
                                    className="shrink-0 rounded-[4px] px-1.5 py-0.5 text-[12px] text-ink/50 transition-colors hover:text-navy"
                                >
                                    ×
                                </button>
                            </li>
                        ))}
                    </ul>
                )}
            </ContextSection>
        </>
    ) : undefined;

    const trashNote = async () => {
        if (!note) return;
        await fetch('/api/notes/' + note.id + '/trash', {
            method: 'POST',
            headers: { Accept: 'application/json' },
        });
        router.visit('/notes');
    };

    const deleteMemory = async (memory: Observation) => {
        if (!window.confirm('Delete this memory permanently?')) return;
        await fetch('/api/observations/' + memory.id + '/delete', {
            method: 'POST',
            headers: { Accept: 'application/json' },
        });
        router.reload();
    };

    return (
        <AppShell context={context}>
            <Head title={note ? note.title : 'Engram'} />
            {note ? (
                <article className="mx-auto max-w-[760px] px-8 py-10">
                    <div className="font-mono text-[11px] uppercase tracking-[0.08em] text-blue">{note.path}</div>
                    <h1 className="mt-2 font-serif text-[34px] leading-tight font-medium text-navy">{note.title}</h1>
                    <div className="mt-3">
                        <button
                            type="button"
                            onClick={() => void trashNote()}
                            data-testid="note-delete"
                            className="rounded-[6px] border border-line px-2.5 py-1 text-[12px] text-ink/70 transition-colors hover:border-navy hover:text-navy"
                        >
                            Delete note (move to Trash)
                        </button>
                    </div>
                    <div className="mt-8">
                        <NoteEditor noteId={note.id} initialContent={content} />
                    </div>
                </article>
            ) : (
                <div className="flex h-full items-center justify-center p-8">
                    <div className="max-w-sm text-center">
                        <p className="font-serif text-[26px] text-navy">Your vault is quiet.</p>
                        <p className="mt-2 text-[13px] text-ink/60">
                            Create a note or run <code className="font-mono text-[12px]">vault:index</code> to begin.
                        </p>
                    </div>
                </div>
            )}
        </AppShell>
    );
}
