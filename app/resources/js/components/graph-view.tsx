import { router } from '@inertiajs/react';
import { useEffect, useMemo, useRef, useState } from 'react';
import type { PointerEvent as ReactPointerEvent, WheelEvent as ReactWheelEvent } from 'react';

export interface GraphNode {
    id: number;
    title: string;
    path: string;
    degree: number;
    orphan: boolean;
}

export interface GraphEdge {
    from: number;
    to: number;
}

interface Pos {
    x: number;
    y: number;
}

interface Vel extends Pos {
    vx: number;
    vy: number;
}

const W = 1000;
const H = 700;
const CX = W / 2;
const CY = H / 2;
const MAX_STEPS = 320;
const MIN_K = 0.25;
const MAX_K = 4;

function nodeRadius(node: GraphNode): number {
    return Math.min(18, 5 + Math.sqrt(node.degree) * 3.5);
}

function truncate(text: string, max: number): string {
    return text.length > max ? text.slice(0, max - 1) + '…' : text;
}

/** Deterministic seed: highest-degree note in the centre, the rest on a golden-angle spiral (orphans end up outermost). */
function initialPositions(nodes: GraphNode[]): Pos[] {
    const sorted = [...nodes].sort((a, b) => b.degree - a.degree || a.title.localeCompare(b.title));
    const byId = new Map<number, Pos>();
    sorted.forEach((node, i) => {
        if (i === 0) {
            byId.set(node.id, { x: CX, y: CY });
            return;
        }
        const r = 44 * Math.sqrt(i) + 36;
        const angle = i * 2.399963;
        byId.set(node.id, { x: CX + r * Math.cos(angle), y: CY + r * Math.sin(angle) });
    });
    return nodes.map((node) => byId.get(node.id) ?? { x: CX, y: CY });
}

export default function GraphView({ nodes, edges }: { nodes: GraphNode[]; edges: GraphEdge[] }) {
    const [positions, setPositions] = useState<Pos[]>(() => initialPositions(nodes));
    const [hoverId, setHoverId] = useState<number | null>(null);
    const [view, setView] = useState({ x: 0, y: 0, k: 1 });
    const svgRef = useRef<SVGSVGElement>(null);

    const adjacency = useMemo(() => {
        const map = new Map<number, Set<number>>();
        for (const node of nodes) map.set(node.id, new Set());
        for (const edge of edges) {
            map.get(edge.from)?.add(edge.to);
            map.get(edge.to)?.add(edge.from);
        }
        return map;
    }, [nodes, edges]);

    const highlighted = useMemo(() => {
        if (hoverId === null) return null;
        const set = new Set<number>([hoverId, ...(adjacency.get(hoverId) ?? [])]);
        return set;
    }, [adjacency, hoverId]);

    // Capped force settle: repulsion + edge springs + gentle centring, run
    // incrementally on rAF so interaction stays responsive while it settles.
    useEffect(() => {
        const state: Vel[] = initialPositions(nodes).map((p) => ({ ...p, vx: 0, vy: 0 }));
        const indexById = new Map(nodes.map((node, i) => [node.id, i] as const));
        const springs = edges
            .map((edge) => ({ a: indexById.get(edge.from), b: indexById.get(edge.to) }))
            .filter((s): s is { a: number; b: number } => s.a !== undefined && s.b !== undefined);
        let raf = 0;
        let steps = 0;

        const tick = () => {
            for (let s = 0; s < 4 && steps < MAX_STEPS; s++, steps++) {
                const fx = new Float64Array(state.length);
                const fy = new Float64Array(state.length);
                for (let i = 0; i < state.length; i++) {
                    for (let j = i + 1; j < state.length; j++) {
                        const dx = state[i].x - state[j].x;
                        const dy = state[i].y - state[j].y;
                        const d2 = Math.max(dx * dx + dy * dy, 1);
                        const d = Math.sqrt(d2);
                        const f = Math.min(1600 / d2, 2);
                        const ux = (dx / d) * f;
                        const uy = (dy / d) * f;
                        fx[i] += ux;
                        fy[i] += uy;
                        fx[j] -= ux;
                        fy[j] -= uy;
                    }
                }
                for (const { a, b } of springs) {
                    const dx = state[b].x - state[a].x;
                    const dy = state[b].y - state[a].y;
                    const d = Math.max(Math.hypot(dx, dy), 1);
                    const f = ((d - 170) / d) * 0.02;
                    fx[a] += dx * f;
                    fy[a] += dy * f;
                    fx[b] -= dx * f;
                    fy[b] -= dy * f;
                }
                for (let i = 0; i < state.length; i++) {
                    fx[i] += (CX - state[i].x) * 0.0009;
                    fy[i] += (CY - state[i].y) * 0.0009;
                    state[i].vx = Math.max(-8, Math.min(8, (state[i].vx + fx[i]) * 0.82));
                    state[i].vy = Math.max(-8, Math.min(8, (state[i].vy + fy[i]) * 0.82));
                    state[i].x = Math.max(24, Math.min(W - 24, state[i].x + state[i].vx));
                    state[i].y = Math.max(24, Math.min(H - 24, state[i].y + state[i].vy));
                }
            }
            setPositions(state.map((p) => ({ x: p.x, y: p.y })));
            if (steps < MAX_STEPS) raf = requestAnimationFrame(tick);
        };

        raf = requestAnimationFrame(tick);
        return () => cancelAnimationFrame(raf);
    }, [nodes, edges]);

    function toSvg(clientX: number, clientY: number): Pos | null {
        const svg = svgRef.current;
        if (!svg) return null;
        const ctm = svg.getScreenCTM();
        if (!ctm) return null;
        const point = svg.createSVGPoint();
        point.x = clientX;
        point.y = clientY;
        const converted = point.matrixTransform(ctm.inverse());
        return { x: converted.x, y: converted.y };
    }

    function zoomAt(loc: Pos, factor: number) {
        setView((v) => {
            const k = Math.max(MIN_K, Math.min(MAX_K, v.k * factor));
            return { k, x: loc.x - (loc.x - v.x) * (k / v.k), y: loc.y - (loc.y - v.y) * (k / v.k) };
        });
    }

    function startPan(event: ReactPointerEvent) {
        const start = toSvg(event.clientX, event.clientY);
        if (!start) return;
        const startView = { ...view };
        const move = (e: PointerEvent) => {
            const current = toSvg(e.clientX, e.clientY);
            if (!current) return;
            setView({ ...startView, x: startView.x + (current.x - start.x), y: startView.y + (current.y - start.y) });
        };
        const up = () => {
            window.removeEventListener('pointermove', move);
            window.removeEventListener('pointerup', up);
        };
        window.addEventListener('pointermove', move);
        window.addEventListener('pointerup', up);
    }

    function onWheel(event: ReactWheelEvent<SVGSVGElement>) {
        const loc = toSvg(event.clientX, event.clientY);
        if (!loc) return;
        zoomAt(loc, event.deltaY < 0 ? 1.12 : 1 / 1.12);
    }

    const hovered = hoverId !== null ? nodes.find((node) => node.id === hoverId) : undefined;
    const showAllLabels = nodes.length <= 24;

    return (
        <div className="relative flex min-h-0 flex-1 flex-col">
            <svg
                ref={svgRef}
                className="block h-full w-full touch-none select-none"
                viewBox={`0 0 ${W} ${H}`}
                preserveAspectRatio="xMidYMid meet"
                role="img"
                aria-label="Note link graph"
                onWheel={onWheel}
            >
                <rect x={-2000} y={-2000} width={5000} height={5000} fill="transparent" onPointerDown={startPan} style={{ cursor: 'grab' }} />
                <g transform={`translate(${view.x} ${view.y}) scale(${view.k})`}>
                    {edges.map((edge, i) => {
                        const a = positions[nodes.findIndex((n) => n.id === edge.from)];
                        const b = positions[nodes.findIndex((n) => n.id === edge.to)];
                        if (!a || !b) return null;
                        const isHighlighted = highlighted !== null && highlighted.has(edge.from) && highlighted.has(edge.to);
                        const isDimmed = highlighted !== null && !isHighlighted;
                        return (
                            <line
                                key={i}
                                x1={a.x}
                                y1={a.y}
                                x2={b.x}
                                y2={b.y}
                                strokeWidth={isHighlighted ? 2 : 1}
                                className={isHighlighted ? 'stroke-navy' : 'stroke-line'}
                                opacity={isDimmed ? 0.12 : isHighlighted ? 0.9 : 0.55}
                            />
                        );
                    })}
                    {nodes.map((node, i) => {
                        const pos = positions[i] ?? { x: CX, y: CY };
                        const r = nodeRadius(node);
                        const isHovered = hoverId === node.id;
                        const isDimmed = highlighted !== null && !highlighted.has(node.id);
                        const showLabel = isHovered || node.degree >= 4 || showAllLabels;
                        return (
                            <g
                                key={node.id}
                                opacity={isDimmed ? 0.18 : 1}
                                style={{ cursor: 'pointer' }}
                                onMouseEnter={() => setHoverId(node.id)}
                                onMouseLeave={() => setHoverId(null)}
                                onClick={() => router.visit('/notes/' + node.id)}
                            >
                                <title>{node.path}</title>
                                <circle
                                    cx={pos.x}
                                    cy={pos.y}
                                    r={r}
                                    strokeWidth={1.5}
                                    className={node.orphan ? 'fill-raised stroke-line' : isHovered ? 'fill-navy stroke-paper' : 'fill-blue stroke-paper'}
                                />
                                {showLabel ? (
                                    <text
                                        x={pos.x}
                                        y={pos.y - r - 6}
                                        textAnchor="middle"
                                        fontSize={12}
                                        className="pointer-events-none fill-navy"
                                    >
                                        {truncate(node.title, 26)}
                                    </text>
                                ) : null}
                            </g>
                        );
                    })}
                </g>
            </svg>

            <div className="absolute top-3 right-3 flex gap-1">
                <button
                    type="button"
                    data-testid="graph-zoom-in"
                    aria-label="Zoom in"
                    onClick={() => zoomAt({ x: CX, y: CY }, 1.25)}
                    className="h-8 w-8 rounded-[6px] border border-line bg-raised text-[15px] text-ink/70 transition-colors hover:text-navy"
                >
                    +
                </button>
                <button
                    type="button"
                    data-testid="graph-zoom-out"
                    aria-label="Zoom out"
                    onClick={() => zoomAt({ x: CX, y: CY }, 1 / 1.25)}
                    className="h-8 w-8 rounded-[6px] border border-line bg-raised text-[15px] text-ink/70 transition-colors hover:text-navy"
                >
                    −
                </button>
                <button
                    type="button"
                    data-testid="graph-reset"
                    onClick={() => setView({ x: 0, y: 0, k: 1 })}
                    className="h-8 rounded-[6px] border border-line bg-raised px-2 text-[12px] text-ink/70 transition-colors hover:text-navy"
                >
                    Reset
                </button>
            </div>

            {hovered ? (
                <div className="pointer-events-none absolute bottom-3 left-3 max-w-[320px] rounded-[8px] border border-line bg-raised px-3 py-2 text-[12px]">
                    <p className="truncate font-medium text-navy">{hovered.title}</p>
                    <p className="truncate font-mono text-[11px] text-ink/50">
                        {hovered.path} · {hovered.degree} {hovered.degree === 1 ? 'link' : 'links'}
                        {hovered.orphan ? ' · orphan' : ''}
                    </p>
                </div>
            ) : null}
        </div>
    );
}
