import { IconButton } from "@/components/Button";
import { Clickable } from "@/components/Clickable";
import Github from "@/components/icons/Github";
import { Box } from "@/components/layout/Box";
import { ClickableInternalLink } from "@/components/Links";
import { PopoutContent, PopoutRoot, PopoutTrigger } from "@/components/Popout";
import { Position } from "@/components/Popout/enums";
import { cn } from "@/utils/cn";
import { BUNDLE_ARCHIVE_FILENAME, BUNDLE_ARCHIVE_URL, GITHUB_REPO_URL } from "@/utils/constants";

import { useModuleViewerStore } from "../-data";

import { DownloadIcon, EllipsisIcon, SettingsIcon, Undo2Icon } from "lucide-react";
import { useState } from "react";

const MENU_ITEM_CN = cn("flex min-h-11 w-full items-center gap-3 rounded-md px-3 text-left text-fg-500 hover:bg-bg-50/50 active:bg-bg-50");

interface MobileActionsMenuProps {
    onOpenSettings(): void;
}

export function MobileActionsMenu({ onOpenSettings }: MobileActionsMenuProps) {
    const buildHash = useModuleViewerStore(({ buildHash }) => buildHash);
    const [open, setOpen] = useState(false);

    return (
        <PopoutRoot
            open={open}
            onOpen={() => {
                setOpen(true);
            }}
            onClose={() => {
                setOpen(false);
            }}
        >
            <PopoutTrigger>
                <IconButton
                    label="More Actions"
                    colorType="outline"
                    color="neutral"
                    className="border-2 border-fg-700"
                    onClick={undefined}
                >
                    <EllipsisIcon />
                </IconButton>
            </PopoutTrigger>
            <PopoutContent position={Position.BOTTOM}>
                <Box
                    className="w-64 p-1"
                    onClick={() => {
                        setOpen(false);
                    }}
                >
                    <Clickable
                        tag="button"
                        className={MENU_ITEM_CN}
                        onClick={onOpenSettings}
                    >
                        <SettingsIcon />
                        Settings
                    </Clickable>
                    <Clickable
                        tag="a"
                        className={MENU_ITEM_CN}
                        href={BUNDLE_ARCHIVE_URL(buildHash)}
                        download={BUNDLE_ARCHIVE_FILENAME(buildHash)}
                    >
                        <DownloadIcon />
                        Download Bundle
                    </Clickable>
                    <ClickableInternalLink
                        tag="a"
                        className={MENU_ITEM_CN}
                        to="/e"
                    >
                        <Undo2Icon />
                        Choose Another Build
                    </ClickableInternalLink>
                    <Clickable
                        tag="a"
                        className={MENU_ITEM_CN}
                        href={GITHUB_REPO_URL}
                        target="_blank"
                    >
                        <Github />
                        Source Code
                    </Clickable>
                </Box>
            </PopoutContent>
        </PopoutRoot>
    );
}
