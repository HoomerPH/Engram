import { Head, Link } from '@inertiajs/react';

import GraphView from '../../components/graph-view';
import type { GraphEdge, GraphNode } from '../../components/graph-view';
import AppShell from '../../layouts/app-shell';

export default function Index({ nodes, edges }: { nodes: GraphNode[]; edges: GraphEdge[] }) {
    return (
        <AppShell>
            <Head title="Graph" />
            <div className="mx-auto flex h-full w-full max-w-[1200px] flex-col px-8 py-8">
                <h1 className="font-serif text-[26px] font-medium text-navy">Graph</h1>
                <p className="mt-1 text-[13px] text-ink/50">
                    {nodes.length} {nodes.length === 1 ? 'note' : 'notes'} · {edges.length}{' '}
                    {edges.length === 1 ? 'link' : 'links'} · drag to pan, scroll to zoom, click a note to open
                    it.
                </p>

                {nodes.length === 0 ? (
                    <div className="mt-10 rounded-[10px] border border-dashed border-line p-10 text-center">
                        <p className="font-serif text-[20px] text-navy">Your vault is quiet.</p>
                        <p className="mt-1 text-[13px] text-ink/50">
                            Write a note and link it with [[wikilinks]] — it will appear here.
                        </p>
                        <Link
                            href="/notes"
                            className="mt-4 inline-block h-8 rounded-[6px] bg-navy px-3 py-1.5 text-[13px] text-paper transition-opacity hover:opacity-90"
                        >
                            Go to notes
                        </Link>
                    </div>
                ) : (
                    <div
                        data-testid="note-graph"
                        className="mt-6 flex min-h-0 flex-1 flex-col overflow-hidden rounded-[10px] border border-line bg-paper"
                        style={{
                            backgroundImage: 'radial-gradient(var(--line) 1px, transparent 1px)',
                            backgroundSize: '24px 24px',
                        }}
                    >
                        <GraphView nodes={nodes} edges={edges} />
                    </div>
                )}
            </div>
        </AppShell>
    );
}
