import { useControlledState } from "@/hooks/controlledState";
import { useRect } from "@/hooks/rect";
import { error } from "@/utils/error";
import { autoUpdate, flip, offset, type Placement, type ReferenceType, shift, useFloating } from "@floating-ui/react";

import { Position } from "./enums";
import { Clickable } from "../Clickable";

import { createContext, type PropsWithChildren, use, useEffect, useMemo, useRef, useState } from "react";

export interface PopoutRootProps extends PropsWithChildren {
    open?: boolean;
    onClose?(): void;
    onOpen?(): void;
}

export interface PopoutTriggerProps extends PropsWithChildren {
}

export interface PopoutContentProps extends PropsWithChildren {
    position?: Position;
    /**
     * distance from the trigger and the edges of the screen in px
     *
     * not used by {@link Position.CENTER}
     *
     * @default 8
     */
    offset?: number;
    onDismiss?(): void;
}

interface InternalPopoutContext {
    open(): void;
    close(): void;
    isOpen: boolean;
    setRect(rect: DOMRectReadOnly | undefined): void;
    rect?: DOMRectReadOnly;
}

const InternalPopoutContext = createContext<InternalPopoutContext | null>(null);

InternalPopoutContext.displayName = "InternalPopoutContext";

function usePopoutContextInternal(): InternalPopoutContext {
    const ctx = use(InternalPopoutContext);

    if (ctx == null) {
        error("usePopoutContextInternal must be used within a Popout2.Root");
    }
    return ctx;
}

const floatingPositionMap: Record<Position, Placement> = {
    [Position.TOP]: "top",
    [Position.BOTTOM]: "bottom",
    [Position.LEFT]: "left",
    [Position.RIGHT]: "right",
    [Position.CENTER]: "bottom",
};

const centeredPlacement = offset(({ rects: { reference, floating } }) => -(reference.height + floating.height) / 2);

export function PopoutRoot({ children, open: _value, onClose, onOpen }: PopoutRootProps) {
    const [isOpen, setIsOpen] = useControlledState({
        initialValue: false,
        debugName: "Popout2.Open",
        managedValue: _value,
        handleChange(open) {
            if (open) {
                onOpen?.();
            } else {
                onClose?.();
            }
        },
    });

    const [rect, setRect] = useState<DOMRectReadOnly>();

    const api = useMemo<InternalPopoutContext>(() => ({
        open() {
            setIsOpen(true);
        },
        close() {
            setIsOpen(false);
        },
        setRect,
        rect,
        isOpen,
    }), [isOpen, rect, setIsOpen]);

    return (
        <InternalPopoutContext value={api}>
            {children}
        </InternalPopoutContext>
    );
}

export function PopoutTrigger({ children }: PopoutTriggerProps) {
    const ctx = usePopoutContextInternal();
    const [el, setEl] = useState<HTMLElement | null>(null);
    const rect = useRect(el);

    useEffect(() => {
        ctx.setRect(rect);
    }, [rect, ctx]);

    return (
        <Clickable
            ref={setEl}
            className="contents"
            onClick={ctx.open}
        >
            {children}
        </Clickable>
    );
}

export function PopoutContent({
    children,
    position = Position.TOP,
    offset: offsetLen = 8,
    onDismiss,
}: PopoutContentProps) {
    const ctx = usePopoutContextInternal();
    const ref = useRef<HTMLDivElement>(null);

    useEffect(() => {
        if (ctx.isOpen) {
            ref.current?.showPopover();
        } else {
            ref.current?.hidePopover();
        }
    }, [ctx.isOpen]);

    const {
        refs: {
            setFloating,
            setPositionReference,
        },
        elements: {
            floating: contentEl,
        },
        floatingStyles,
        update,
    } = useFloating<HTMLDivElement>({
        placement: floatingPositionMap[position],
        strategy: "fixed",
        transform: false,
        middleware: position === Position.CENTER
            ? [centeredPlacement]
            : [
                offset(offsetLen),
                shift({
                    padding: offsetLen,
                }),
                flip(),
            ],
    });

    useEffect(() => {
        const { rect, isOpen } = ctx;

        if (!isOpen || !rect || !contentEl) {
            return;
        }

        const reference: ReferenceType = {
            getBoundingClientRect() {
                return rect;
            },
        };

        setPositionReference(reference);
        return autoUpdate(reference, contentEl, update);
    }, [ctx, contentEl, setPositionReference, update]);

    return (
        <div
            ref={ref}
            popover="auto"
            onToggle={({ newState }) => {
                // things like esc and android back button can close it
                if (newState === "closed" && ctx.isOpen) {
                    onDismiss?.();
                    ctx.close();
                }
            }}
        >
            <div
                className="fixed inset-fill"
                onClick={() => {
                    onDismiss?.();
                    ctx.close();
                }}
            >
                <div
                    ref={setFloating}
                    style={floatingStyles}
                    onClick={(e) => {
                        e.stopPropagation();
                    }}
                >
                    {children}
                </div>
            </div>
        </div>
    );
}
