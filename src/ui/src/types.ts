export type Page = 0 | 1 | 2 | 3 | 4 | 5 | 6;
export type Projection = "onePoint" | "twoPoint" | "threePoint" | "orthographic";
export type FlagName = "cull" | "depth" | "reverse" | "clipTest" | "shadows" | "reflections";
export type Field2d =
  | "angle"
  | "pivotX"
  | "pivotY"
  | "shiftX"
  | "shiftY"
  | "scaleX"
  | "scaleY"
  | "shear";
export type Field3d =
  | "rotationX"
  | "rotationY"
  | "rotationZ"
  | "translationX"
  | "translationY"
  | "translationZ"
  | "pivotX"
  | "pivotY"
  | "pivotZ"
  | "scaleX"
  | "scaleY"
  | "scaleZ"
  | "shear";

export type Flags = {
  cull: boolean;
  depth: boolean;
  reverse: boolean;
  clipTest: boolean;
  shadows: boolean;
  reflections: boolean;
};

export type Stats = { rays: number; milliseconds: number };

export type Snapshot = {
  page: Page;
  projection: Projection;
  flags: Flags;
  transform2d: {
    angle: number;
    pivot: [number, number];
    shift: [number, number];
    scale: [number, number];
    shear: number;
    mirror: boolean;
  };
  transform3d: {
    rotation: [number, number, number];
    translation: [number, number, number];
    pivot: [number, number, number];
    scale: [number, number, number];
    mirror: [boolean, boolean, boolean];
    shear: number;
  };
  raySamples: number;
  stats: Stats;
};

export type Command =
  | { kind: "noop" }
  | { kind: "setPage"; page: Page }
  | { kind: "setProjection"; projection: Projection }
  | { kind: "setFlag"; flag: FlagName; value: boolean }
  | { kind: "nudge2d"; field: Field2d; delta: number }
  | { kind: "set2d"; field: Field2d; value: number }
  | { kind: "nudge3d"; field: Field3d; delta: number }
  | { kind: "set3d"; field: Field3d; value: number }
  | { kind: "setMirror2d"; value: boolean }
  | { kind: "setMirror3d"; axis: 0 | 1 | 2; value: boolean }
  | { kind: "setRay"; shadows?: boolean; reflections?: boolean; samples?: number }
  | { kind: "resetView" };

export type RenderResult = {
  frameId: number;
  width: number;
  height: number;
  page: Page;
  stats: Snapshot["stats"];
  snapshot: Snapshot;
};
