import { ToggleButtonGroup } from "@/components/ToggleButtonGroup";
import { visibleIf } from "@/utils/react";

import { ModuleExports } from "./Exports";
import { ModuleList } from "./ModuleList";
import { ModuleSearch } from "./Search";
import * as styles from "../../-styles.module.scss";

import { FilesIcon, ListTreeIcon, SearchIcon } from "lucide-react";
import { Activity, useState } from "react";

const enum SidebarTab {
    MODULES,
    SEARCH,
    EXPORTS,
}

export function ExplorerSidebar() {
    const [tab, setTab] = useState(SidebarTab.MODULES);

    return (
        <div className="flex w-72 shrink-0 flex-col max-md:absolute max-md:inset-0 max-md:z-10 max-md:w-full max-md:bg-bg-200">
            <div className="flex items-center justify-center">
                <ToggleButtonGroup<SidebarTab>
                    className="m-2 mb-0 rounded-lg border-2 border-fg-700 p-2"
                    itemClassName={styles.touchTarget}
                    selectedItem={tab}
                    onSelectItem={setTab}
                    items={[
                        {
                            id: SidebarTab.MODULES,
                            label: "Modules",
                            renderIcon() {
                                return <FilesIcon />;
                            },
                        },
                        {
                            id: SidebarTab.SEARCH,
                            label: "Search",
                            renderIcon() {
                                return <SearchIcon />;
                            },
                        },
                        {
                            id: SidebarTab.EXPORTS,
                            label: "Exports",
                            renderIcon() {
                                return <ListTreeIcon />;
                            },
                        },
                    ]}
                />
            </div>
            <div className="flex min-h-0 grow">
                <Activity mode={visibleIf(tab === SidebarTab.MODULES)}>
                    <ModuleList />
                </Activity>
                <Activity mode={visibleIf(tab === SidebarTab.SEARCH)} >
                    <ModuleSearch />
                </Activity>
                <Activity mode={visibleIf(tab === SidebarTab.EXPORTS)} >
                    <ModuleExports />
                </Activity>
            </div>
        </div>
    );
}

