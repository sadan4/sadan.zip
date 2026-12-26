import { useMediaQuery } from "@/hooks/mediaQuery";
import type { Monaco } from "@/utils/monaco";

import { ModuleViewerStore, ViewMode } from "../-data";

const MOBILE_QUERY = "(width < 48rem)";

export function useIsMobile() {
    return useMediaQuery(MOBILE_QUERY);
}

export function showPickedModuleOnMobile() {
    if (!matchMedia(MOBILE_QUERY).matches) {
        return;
    }

    const { updateActivePanel, updateMobileSidebarOpen } = ModuleViewerStore.getState();

    // change view to code if needed
    updateActivePanel(ViewMode.CODE);
    updateMobileSidebarOpen(false);
}

type EditorOptions = Monaco.editor.IStandaloneEditorConstructionOptions;


const DESKTOP_EDITOR_OPTIONS: EditorOptions = {
    minimap: { enabled: true },
    wordWrap: "off",
    glyphMargin: true,
    lineNumbersMinChars: 5,
    lineDecorationsWidth: 10,
};

const MOBILE_EDITOR_OPTIONS: EditorOptions = {
    minimap: { enabled: false },
    wordWrap: "on",
    glyphMargin: false,
    lineNumbersMinChars: 3,
    lineDecorationsWidth: 4,
};

export function getEditorOptions(isMobile: boolean): EditorOptions {
    return isMobile ? MOBILE_EDITOR_OPTIONS : DESKTOP_EDITOR_OPTIONS;
}
