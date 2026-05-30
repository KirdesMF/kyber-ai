import type { FolderNode, Project, Workspace } from "./types";

export const workspace: Workspace = {
  name: "Kyber",
  rootPath: "~/code",
  branch: "setup",
  health: "project setup mode"
};

export const projects: Project[] = [
  {
    id: "kyber-ai",
    name: "kyber-ai",
    rootPath: "~/code/kyber-ai",
    worktrees: [
      {
        id: "kyber-main",
        name: "main",
        path: "~/code/kyber-ai",
        branch: "main",
        status: "dirty",
        tree: [
          {
            id: "kyber-src",
            name: "src",
            type: "folder",
            children: [
              {
                id: "kyber-agentic",
                name: "agentic",
                type: "folder",
                children: [
                  { id: "kyber-layout", name: "AgenticLayout.svelte", type: "file" },
                  { id: "kyber-sidebar", name: "Sidebar.svelte", type: "file" },
                  { id: "kyber-inspector", name: "InspectorPanel.svelte", type: "file" }
                ]
              },
              { id: "kyber-routes", name: "routes", type: "folder", children: [{ id: "kyber-page", name: "+page.svelte", type: "file" }] }
            ]
          },
          { id: "kyber-tauri", name: "src-tauri", type: "folder", children: [{ id: "kyber-lib", name: "lib.rs", type: "file" }] },
          { id: "kyber-plan", name: "PLAN.md", type: "file" },
          { id: "kyber-package", name: "package.json", type: "file" }
        ]
      }
    ]
  }
];

export function projectTree(projectName: string): FolderNode[] {
  const id = projectName.toLowerCase().replace(/[^a-z0-9]+/g, "-").replace(/^-|-$/g, "") || "project";

  return [
    {
      id: `${id}-src`,
      name: "src",
      type: "folder",
      children: [
        { id: `${id}-main`, name: "main.ts", type: "file" },
        { id: `${id}-readme`, name: "README.md", type: "file" }
      ]
    },
    { id: `${id}-gitignore`, name: ".gitignore", type: "file" },
    { id: `${id}-package`, name: "package.json", type: "file" }
  ];
}
