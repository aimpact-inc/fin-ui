//! Sankey diagram layout: longest-path column assignment, barycenter crossing reduction,
//! and cubic Bézier ribbon edges.

use std::collections::VecDeque;

use super::{CubicBezier, LayoutError, Point, Rect, require_finite, validate_positive_rect};

/// One directed weighted flow edge between two nodes in a Sankey diagram.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SankeyLinkInput {
    pub source: usize,
    pub target: usize,
    pub value: f64,
}

/// Configuration for [`sankey_layout`].
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SankeyConfig {
    /// Target bounding box for the entire diagram.
    pub bounds: Rect,
    /// Horizontal width of each node rectangle.
    pub node_width: f64,
    /// Minimum vertical gap between adjacent nodes in the same column.
    pub node_padding: f64,
    /// Number of forward/backward barycenter relaxation sweeps (default `32`).
    pub iterations: usize,
    /// Horizontal cubic Bézier handle ratio in `(0.0, 1.0]` (default `0.5`).
    pub curvature: f64,
}

impl SankeyConfig {
    /// Creates a Sankey configuration with default `iterations = 32` and `curvature = 0.5`.
    #[must_use]
    pub const fn new(bounds: Rect, node_width: f64, node_padding: f64) -> Self {
        Self {
            bounds,
            node_width,
            node_padding,
            iterations: 32,
            curvature: 0.5,
        }
    }
}

/// Positioned node in a laid-out Sankey diagram.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SankeyNode {
    /// Node index `0..node_count`.
    pub index: usize,
    /// Longest-path column index starting at `0` for source nodes.
    pub column: usize,
    /// Flow value of the node: `max(sum(incoming), sum(outgoing))`.
    pub value: f64,
    /// Positioned bounding box of the node.
    pub rect: Rect,
}

/// Positioned flow ribbon in a laid-out Sankey diagram, bounded by top and bottom cubic Bézier curves.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SankeyLink {
    /// Original index of the link in the input `links` slice.
    pub index: usize,
    pub source: usize,
    pub target: usize,
    pub value: f64,
    /// Vertical thickness `value * ky`, identical at both source and target attachments.
    pub thickness: f64,
    /// Top boundary curve from source right edge to target left edge.
    pub top: CubicBezier,
    /// Bottom boundary curve from source right edge to target left edge.
    pub bottom: CubicBezier,
}

/// Complete geometry of a Sankey diagram.
#[derive(Debug, Clone, PartialEq)]
pub struct SankeyLayout {
    /// Nodes ordered by node index `0..node_count`.
    pub nodes: Vec<SankeyNode>,
    /// Links ordered by original input index `0..links.len()`.
    pub links: Vec<SankeyLink>,
    /// Number of columns (`max(column) + 1`).
    pub column_count: usize,
}

/// Each node's flow as a percentage of the graph's total root flow, rounded to one decimal place (`12.3` is 12.3%).
///
/// The roots are the column-0 nodes, those with no incoming link, and the denominator is the sum of their values.
/// With a single root that is the root's own value, so the root reads 100%. With several, the shares are of the
/// combined root flow, so the roots together read 100%. A node that sends out more than it takes in can exceed 100%.
/// Ordered by node index. The total is positive for any layout [`sankey_layout`] returns, since it rejects a graph
/// without flow.
#[must_use]
pub fn sankey_root_shares(layout: &SankeyLayout) -> Vec<f64> {
    let total: f64 = layout
        .nodes
        .iter()
        .filter(|n| n.column == 0)
        .map(|n| n.value)
        .sum();
    layout
        .nodes
        .iter()
        .map(|n| (n.value / total * 1000.0).round() / 10.0)
        .collect()
}

/// Computes a Sankey diagram layout for a directed acyclic flow graph.
///
/// Combines three published layout definitions:
/// 1. **Longest-path column assignment**: Kahn topological sort assigning each node `v` to
///    `column(v) = max_{(u, v) ∈ E} (column(u) + 1)` with `column(source) = 0`
///    (longest-path DAG layering; Sugiyama, Tagawa, and Toda 1981).
/// 2. **Crossing reduction and vertical relaxation**: iterative forward and backward
///    weighted-barycenter sweeps across columns with within-node link sorting by opposite-end
///    vertical position and collision separation
///    (Kozo Sugiyama, Shojiro Tagawa, and Mitsuhiko Toda, 1981, *"Methods for Visual
///    Understanding of Hierarchical System Structures"*, IEEE Transactions on Systems, Man,
///    and Cybernetics, 11(2), pp. 109–125).
/// 3. **Constant-thickness cubic Bézier ribbons**: top and bottom horizontal-tangent cubic
///    Bézier edges connecting `[y_src, y_src + thickness]` on the source's right face to
///    `[y_dst, y_dst + thickness]` on the target's left face
///    (Patrick Riehmann, Manfred Hanfler, and Bernd Froehlich, 2005, *"Interactive Sankey
///    Diagrams"*, IEEE Symposium on Information Visualization, pp. 233–240).
///
/// # Errors
///
/// Returns [`LayoutError`] if configuration parameters are non-finite or out of range,
/// `node_count == 0` or `links` is empty, any link references an out-of-bounds node, forms a
/// self-loop or cycle, has a non-finite or negative value, if total flow is zero, or if
/// columns / node padding cannot fit inside `config.bounds`.
pub fn sankey_layout(
    node_count: usize,
    links: &[SankeyLinkInput],
    config: &SankeyConfig,
) -> Result<SankeyLayout, LayoutError> {
    validate_positive_rect(config.bounds, "bounds")?;
    require_finite(config.node_width, "node_width")?;
    require_finite(config.node_padding, "node_padding")?;
    require_finite(config.curvature, "curvature")?;

    if config.node_width <= 0.0 {
        return Err(LayoutError::InvalidValue {
            field: "node_width",
            reason: "must be positive",
        });
    }
    if config.node_padding < 0.0 {
        return Err(LayoutError::InvalidValue {
            field: "node_padding",
            reason: "must be non-negative",
        });
    }
    if config.curvature <= 0.0 || config.curvature > 1.0 {
        return Err(LayoutError::InvalidValue {
            field: "curvature",
            reason: "must be in (0.0, 1.0]",
        });
    }
    if node_count == 0 {
        return Err(LayoutError::EmptyInput { field: "nodes" });
    }
    if links.is_empty() {
        return Err(LayoutError::EmptyInput { field: "links" });
    }

    let mut outgoing: Vec<Vec<usize>> = vec![Vec::new(); node_count];
    let mut incoming: Vec<Vec<usize>> = vec![Vec::new(); node_count];
    let mut in_degree: Vec<usize> = vec![0; node_count];
    let mut in_sum: Vec<f64> = vec![0.0; node_count];
    let mut out_sum: Vec<f64> = vec![0.0; node_count];

    for (idx, link) in links.iter().enumerate() {
        if link.source >= node_count || link.target >= node_count {
            return Err(LayoutError::InvalidGraph {
                reason: "link node index out of bounds",
            });
        }
        if link.source == link.target {
            return Err(LayoutError::InvalidGraph {
                reason: "self-loop is not permitted in a DAG",
            });
        }
        require_finite(link.value, "link.value")?;
        if link.value < 0.0 {
            return Err(LayoutError::InvalidValue {
                field: "link.value",
                reason: "must be non-negative",
            });
        }

        outgoing[link.source].push(idx);
        incoming[link.target].push(idx);
        in_degree[link.target] += 1;
        out_sum[link.source] += link.value;
        in_sum[link.target] += link.value;
    }

    // 1. Longest-path column assignment via Kahn topological sort.
    let mut column_of: Vec<usize> = vec![0; node_count];
    let mut queue: VecDeque<usize> = VecDeque::new();
    for (u, &deg) in in_degree.iter().enumerate() {
        if deg == 0 {
            queue.push_back(u);
        }
    }

    let mut visited = 0_usize;
    while let Some(u) = queue.pop_front() {
        visited += 1;
        for &link_idx in &outgoing[u] {
            let v = links[link_idx].target;
            let candidate_col = column_of[u] + 1;
            if candidate_col > column_of[v] {
                column_of[v] = candidate_col;
            }
            in_degree[v] -= 1;
            if in_degree[v] == 0 {
                queue.push_back(v);
            }
        }
    }

    if visited != node_count {
        return Err(LayoutError::InvalidGraph {
            reason: "graph contains a cycle",
        });
    }

    let column_count = column_of.iter().copied().max().unwrap_or(0) + 1;
    if config.node_width * (column_count as f64) > config.bounds.width {
        return Err(LayoutError::InvalidValue {
            field: "node_width",
            reason: "columns exceed bounds width",
        });
    }

    // 2. Node values and global vertical scale factor ky.
    let mut node_value: Vec<f64> = Vec::with_capacity(node_count);
    for u in 0..node_count {
        require_finite(in_sum[u], "links")?;
        require_finite(out_sum[u], "links")?;
        node_value.push(in_sum[u].max(out_sum[u]));
    }

    let mut columns: Vec<Vec<usize>> = vec![Vec::new(); column_count];
    for (u, &c) in column_of.iter().enumerate() {
        columns[c].push(u);
    }

    let mut ky = f64::INFINITY;
    for col_nodes in &columns {
        let padding_total = (col_nodes.len().saturating_sub(1) as f64) * config.node_padding;
        let available_h = config.bounds.height - padding_total;
        let col_sum: f64 = col_nodes.iter().map(|&u| node_value[u]).sum();
        require_finite(col_sum, "links")?;

        if available_h < 0.0 || (col_sum > 0.0 && available_h <= 0.0) {
            return Err(LayoutError::InvalidValue {
                field: "node_padding",
                reason: "node padding exceeds available height",
            });
        }
        if col_sum > 0.0 {
            ky = ky.min(available_h / col_sum);
        }
    }

    if !ky.is_finite() || ky <= 0.0 {
        return Err(LayoutError::ZeroTotal { field: "links" });
    }

    let node_h: Vec<f64> = node_value.iter().map(|&v| v * ky).collect();
    let link_thickness: Vec<f64> = links.iter().map(|l| l.value * ky).collect();

    let node_x: Vec<f64> = column_of
        .iter()
        .map(|&c| {
            if column_count <= 1 {
                config.bounds.x
            } else {
                config.bounds.x
                    + (c as f64) * (config.bounds.width - config.node_width)
                        / ((column_count - 1) as f64)
            }
        })
        .collect();

    // 3. Initial top-down node placement in each column.
    let mut node_y: Vec<f64> = vec![config.bounds.y; node_count];
    let bounds_y = config.bounds.y;
    let bounds_bottom = config.bounds.bottom();

    for col_nodes in &columns {
        let mut cursor = bounds_y;
        for &u in col_nodes {
            node_y[u] = cursor;
            cursor += node_h[u] + config.node_padding;
        }
        resolve_column_collisions(
            col_nodes,
            &mut node_y,
            &node_h,
            bounds_y,
            bounds_bottom,
            config.node_padding,
        );
    }

    let mut link_src_y: Vec<f64> = vec![0.0; links.len()];
    let mut link_dst_y: Vec<f64> = vec![0.0; links.len()];
    order_links_in_nodes(
        node_count,
        links,
        &mut outgoing,
        &mut incoming,
        &node_y,
        &node_h,
        &link_thickness,
        &mut link_src_y,
        &mut link_dst_y,
    );

    // 4. Iterative forward/backward barycenter crossing reduction & vertical relaxation.
    let mut desired_center: Vec<f64> = vec![0.0; node_count];
    for iter in 0..config.iterations {
        let alpha = 1.0 / (1.0 + 0.1 * (iter as f64));

        // Forward sweep (left to right).
        for col_nodes in columns.iter_mut().skip(1) {
            for &v in col_nodes.iter() {
                let current_center = node_y[v] + node_h[v] * 0.5;
                let mut weighted_sum = 0.0;
                let mut total_w = 0.0;
                for &e in &incoming[v] {
                    let w = links[e].value;
                    if w > 0.0 {
                        let attach_center = link_src_y[e] + link_thickness[e] * 0.5;
                        weighted_sum += w * attach_center;
                        total_w += w;
                    }
                }
                let next_center = if total_w > 0.0 {
                    let target_center = weighted_sum / total_w;
                    current_center + alpha * (target_center - current_center)
                } else {
                    current_center
                };
                desired_center[v] = next_center;
                node_y[v] = next_center - node_h[v] * 0.5;
            }
            col_nodes.sort_by(|&a, &b| {
                desired_center[a]
                    .total_cmp(&desired_center[b])
                    .then_with(|| a.cmp(&b))
            });
            resolve_column_collisions(
                col_nodes,
                &mut node_y,
                &node_h,
                bounds_y,
                bounds_bottom,
                config.node_padding,
            );
        }

        order_links_in_nodes(
            node_count,
            links,
            &mut outgoing,
            &mut incoming,
            &node_y,
            &node_h,
            &link_thickness,
            &mut link_src_y,
            &mut link_dst_y,
        );

        // Backward sweep (right to left).
        for col_nodes in columns.iter_mut().rev().skip(1) {
            for &u in col_nodes.iter() {
                let current_center = node_y[u] + node_h[u] * 0.5;
                let mut weighted_sum = 0.0;
                let mut total_w = 0.0;
                for &e in &outgoing[u] {
                    let w = links[e].value;
                    if w > 0.0 {
                        let attach_center = link_dst_y[e] + link_thickness[e] * 0.5;
                        weighted_sum += w * attach_center;
                        total_w += w;
                    }
                }
                let next_center = if total_w > 0.0 {
                    let target_center = weighted_sum / total_w;
                    current_center + alpha * (target_center - current_center)
                } else {
                    current_center
                };
                desired_center[u] = next_center;
                node_y[u] = next_center - node_h[u] * 0.5;
            }
            col_nodes.sort_by(|&a, &b| {
                desired_center[a]
                    .total_cmp(&desired_center[b])
                    .then_with(|| a.cmp(&b))
            });
            resolve_column_collisions(
                col_nodes,
                &mut node_y,
                &node_h,
                bounds_y,
                bounds_bottom,
                config.node_padding,
            );
        }

        order_links_in_nodes(
            node_count,
            links,
            &mut outgoing,
            &mut incoming,
            &node_y,
            &node_h,
            &link_thickness,
            &mut link_src_y,
            &mut link_dst_y,
        );
    }

    // 5. Assemble final node rectangles and cubic Bézier link ribbons.
    let nodes: Vec<SankeyNode> = (0..node_count)
        .map(|u| SankeyNode {
            index: u,
            column: column_of[u],
            value: node_value[u],
            rect: Rect::new(node_x[u], node_y[u], config.node_width, node_h[u]),
        })
        .collect();

    let out_links: Vec<SankeyLink> = links
        .iter()
        .enumerate()
        .map(|(idx, link)| {
            let x0 = node_x[link.source] + config.node_width;
            let x1 = node_x[link.target];
            let dx = x1 - x0;
            let c1x = x0 + config.curvature * dx;
            let c2x = x1 - config.curvature * dx;

            let t = link_thickness[idx];
            let y0_top = link_src_y[idx];
            let y0_bot = y0_top + t;
            let y1_top = link_dst_y[idx];
            let y1_bot = y1_top + t;

            let top = CubicBezier::new(
                Point::new(x0, y0_top),
                Point::new(c1x, y0_top),
                Point::new(c2x, y1_top),
                Point::new(x1, y1_top),
            );
            let bottom = CubicBezier::new(
                Point::new(x0, y0_bot),
                Point::new(c1x, y0_bot),
                Point::new(c2x, y1_bot),
                Point::new(x1, y1_bot),
            );

            SankeyLink {
                index: idx,
                source: link.source,
                target: link.target,
                value: link.value,
                thickness: t,
                top,
                bottom,
            }
        })
        .collect();

    Ok(SankeyLayout {
        nodes,
        links: out_links,
        column_count,
    })
}

/// Resolves vertical overlaps within a sorted column while clamping every node into
/// `[bounds_y, bounds_bottom]` and preserving at least `padding` between adjacent nodes.
fn resolve_column_collisions(
    col_nodes: &[usize],
    node_y: &mut [f64],
    node_h: &[f64],
    bounds_y: f64,
    bounds_bottom: f64,
    padding: f64,
) {
    if col_nodes.is_empty() {
        return;
    }

    // Top-down pass: enforce top bound and minimum padding downward.
    let first = col_nodes[0];
    if node_y[first] < bounds_y {
        node_y[first] = bounds_y;
    }
    for pair in col_nodes.windows(2) {
        let prev = pair[0];
        let curr = pair[1];
        let min_y = node_y[prev] + node_h[prev] + padding;
        if node_y[curr] < min_y {
            node_y[curr] = min_y;
        }
    }

    // Bottom-up pass: enforce bottom bound and push upward if needed.
    let Some(&last) = col_nodes.last() else {
        return;
    };
    let max_last_y = bounds_bottom - node_h[last];
    if node_y[last] > max_last_y {
        node_y[last] = max_last_y;
        for pair in col_nodes.windows(2).rev() {
            let prev = pair[0];
            let curr = pair[1];
            let max_prev_y = node_y[curr] - padding - node_h[prev];
            if node_y[prev] > max_prev_y {
                node_y[prev] = max_prev_y;
            }
        }
        if node_y[first] < bounds_y {
            node_y[first] = bounds_y;
        }
    }
}

/// Orders outgoing links of each node by target node center `y` and incoming links by
/// source node center `y` to minimize crossings, then stacks link attachment offsets.
#[allow(clippy::too_many_arguments)]
fn order_links_in_nodes(
    node_count: usize,
    links: &[SankeyLinkInput],
    outgoing: &mut [Vec<usize>],
    incoming: &mut [Vec<usize>],
    node_y: &[f64],
    node_h: &[f64],
    link_thickness: &[f64],
    link_src_y: &mut [f64],
    link_dst_y: &mut [f64],
) {
    let center = |u: usize| node_y[u] + node_h[u] * 0.5;

    for u in 0..node_count {
        outgoing[u].sort_by(|&a, &b| {
            let ta = links[a].target;
            let tb = links[b].target;
            center(ta)
                .total_cmp(&center(tb))
                .then_with(|| ta.cmp(&tb))
                .then_with(|| a.cmp(&b))
        });
        let mut cursor = node_y[u];
        for &e in &outgoing[u] {
            link_src_y[e] = cursor;
            cursor += link_thickness[e];
        }

        incoming[u].sort_by(|&a, &b| {
            let sa = links[a].source;
            let sb = links[b].source;
            center(sa)
                .total_cmp(&center(sb))
                .then_with(|| sa.cmp(&sb))
                .then_with(|| a.cmp(&b))
        });
        let mut cursor = node_y[u];
        for &e in &incoming[u] {
            link_dst_y[e] = cursor;
            cursor += link_thickness[e];
        }
    }
}
