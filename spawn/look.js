// What lies behind everything: Otherwake's sky, its neighbour with the ring, and its clouds.
export const shader = `
fn sky(direction: vec3f) -> vec3f { return ow_background(direction); }
fn environment(direction: vec3f) -> vec3f { return ow_background(direction); }
`;
