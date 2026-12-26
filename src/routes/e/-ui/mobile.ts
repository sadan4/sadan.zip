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
    domReadOnly: false,
    editContext: true,
};

const MOBILE_EDITOR_OPTIONS: EditorOptions = {
    minimap: { enabled: false },
    wordWrap: "on",
    glyphMargin: false,
    lineNumbersMinChars: 3,
    lineDecorationsWidth: 4,
    // readonly doesn't set the dom attribyte, making the keyboard open
    domReadOnly: true,
    // chromium uses EDitContext, not textarea, so we need to use this to make it use textarea so domreadonly works
    // https://developer.mozilla.org/en-US/docs/Web/API/EditContext
    editContext: false,
};

export function getEditorOptions(isMobile: boolean): EditorOptions {
    return isMobile ? MOBILE_EDITOR_OPTIONS : DESKTOP_EDITOR_OPTIONS;
}
