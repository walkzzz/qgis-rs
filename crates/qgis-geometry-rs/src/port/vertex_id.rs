//! Port of `src/core/qgsvertexid.h` (QGIS 3.44) — `QgsVertexId`.

/// `QgsVertexId` — a (part, ring, vertex) triple addressing a vertex of a
/// geometry. `vertex = -1` means "from the end" and acts as the initial
/// cursor value in `nextVertex` iteration.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct QgsVertexId {
    /// `part`.
    pub part: i32,
    /// `ring`.
    pub ring: i32,
    /// `vertex` (-1 = last).
    pub vertex: i32,
}

impl Default for QgsVertexId {
    /// `QgsVertexId()` — (0, 0, -1).
    fn default() -> Self {
        Self {
            part: 0,
            ring: 0,
            vertex: -1,
        }
    }
}

impl QgsVertexId {
    /// `QgsVertexId(part, ring, vertex)`.
    pub fn new(part: i32, ring: i32, vertex: i32) -> Self {
        Self { part, ring, vertex }
    }
}
