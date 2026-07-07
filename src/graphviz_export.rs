// BIOTEKENGINE PROFESSIONAL EDITION v1.0.0-OMEGA
// Copyright (c) 2026 BIOTEKENGINE SECURITY RESEARCH
// ALL RIGHTS RESERVED. PROPRIETARY AND CONFIDENTIAL.

use anyhow::Result;
use log::info;
use petgraph::graph::{Graph, NodeIndex};
use petgraph::Direction;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

/// GraphViz DOT format exporter with styling by node type.
pub struct GraphvizExporter;

impl GraphvizExporter {
    /// Export a petgraph to GraphViz DOT format with blood & blade aesthetics.
    pub fn to_dot<N, E>(
        graph: &Graph<N, E>,
        node_labels: &HashMap<NodeIndex, String>,
        node_types: &HashMap<NodeIndex, String>,
    ) -> String
    where
        N: std::fmt::Debug,
        E: std::fmt::Debug,
    {
        let mut dot = String::new();
        dot.push_str("digraph BiotekengineHypergraph {\n");
        dot.push_str(
            "  graph [fontname=\"Share Tech Mono\", bgcolor=\"#0a0a0f\", margin=0, rankdir=LR];\n",
        );
        dot.push_str("  node [fontname=\"Share Tech Mono\", shape=ellipse, style=filled, fontsize=9, fontcolor=\"#e0e0e0\"];\n");
        dot.push_str("  edge [fontname=\"Share Tech Mono\", color=\"#445566\", fontsize=8, arrowhead=vee];\n\n");

        // Node definitions
        for node_idx in graph.node_indices() {
            let label = node_labels
                .get(&node_idx)
                .cloned()
                .unwrap_or_else(|| format!("node_{:?}", node_idx));
            let node_type = node_types
                .get(&node_idx)
                .cloned()
                .unwrap_or_else(|| "unknown".to_string());
            let (shape, color, fillcolor) = Self::node_style(&node_type);
            let safe_label = label.replace("\"", "\'").replace("\n", " \\n");
            dot.push_str(&format!(
                "  \"{}\" [shape={}, color=\"{}\", fillcolor=\"{}\", label=\"{}\"];\n",
                node_idx.index(),
                shape,
                color,
                fillcolor,
                safe_label
            ));
        }

        dot.push_str("\n");

        // Edge definitions
        for edge_idx in graph.edge_indices() {
            if let Some((src, tgt)) = graph.edge_endpoints(edge_idx) {
                dot.push_str(&format!("  \"{}\" -> \"{}\";\n", src.index(), tgt.index()));
            }
        }

        dot.push_str("}\n");
        dot
    }

    fn node_style(node_type: &str) -> (&'static str, &'static str, &'static str) {
        match node_type {
            "finding" | "vulnerability" => ("circle", "#ff0033", "#2d0008"), // Blood red
            "prediction" | "hypothesis" => ("diamond", "#ff00ff", "#2d002d"), // Magenta venom
            "asset" | "target" => ("box", "#00f0ff", "#001a2d"),             // Cyan blade
            "technique" | "attack" => ("ellipse", "#ffaa00", "#2d1a00"),     // Toxic orange
            "mitigation" | "defense" => ("hexagon", "#00ff88", "#002d1a"),   // Acid green
            "knowledge" | "pattern" => ("octagon", "#8800ff", "#1a002d"),    // Violet void
            _ => ("ellipse", "#445566", "#15151f"),                          // Steel default
        }
    }

    /// Export to D3.js force-directed graph JSON format.
    pub fn to_d3_json<N, E>(
        graph: &Graph<N, E>,
        node_labels: &HashMap<NodeIndex, String>,
        node_types: &HashMap<NodeIndex, String>,
    ) -> D3Graph
    where
        N: std::fmt::Debug,
        E: std::fmt::Debug,
    {
        let mut nodes = Vec::new();
        let mut node_id_map = HashMap::new();

        for node_idx in graph.node_indices() {
            let id = node_idx.index();
            let label = node_labels
                .get(&node_idx)
                .cloned()
                .unwrap_or_else(|| format!("node_{}", id));
            let node_type = node_types
                .get(&node_idx)
                .cloned()
                .unwrap_or_else(|| "unknown".to_string());
            let (shape, color, _fill) = Self::node_style(&node_type);
            let group = match node_type.as_str() {
                "finding" | "vulnerability" => 1,
                "prediction" | "hypothesis" => 2,
                "asset" | "target" => 3,
                "technique" | "attack" => 4,
                "mitigation" | "defense" => 5,
                "knowledge" | "pattern" => 6,
                _ => 0,
            };

            nodes.push(D3Node {
                id,
                label,
                group,
                color: color.to_string(),
                node_type,
                radius: 5.0 + (graph.neighbors(node_idx).count() as f64).sqrt() * 2.0,
            });
            node_id_map.insert(node_idx, id);
        }

        let mut links = Vec::new();
        for edge_idx in graph.edge_indices() {
            if let Some((src, tgt)) = graph.edge_endpoints(edge_idx) {
                if let (Some(&source), Some(&target)) =
                    (node_id_map.get(&src), node_id_map.get(&tgt))
                {
                    links.push(D3Link {
                        source,
                        target,
                        value: 1,
                    });
                }
            }
        }

        D3Graph { nodes, links }
    }

    /// Generate a complete interactive HTML file with embedded D3.js visualization.
    pub fn generate_d3_html(graph_json: &str, title: &str) -> String {
        let template = r##"<!DOCTYPE html>
<html lang="en">
<head>
<meta charset="UTF-8">
<meta name="viewport" content="width=device-width, initial-scale=1.0">
<title>__TITLE__ — BIOTEKENGINE Hypergraph</title>
<script src="https://d3js.org/d3.v7.min.js"></script>
<style>
@import url('https://fonts.googleapis.com/css2?family=Share+Tech+Mono&display=swap');
body {{ margin:0; overflow:hidden; background:#0a0a0f; font-family:'Share Tech Mono',monospace; }}
#graph {{ width:100vw; height:100vh; }}
.node {{ cursor:pointer; }}
.node:hover {{ stroke:#fff; stroke-width:2px; }}
.link {{ stroke-opacity:0.4; }}
.tooltip {{ position:absolute; padding:8px 12px; background:rgba(10,10,15,0.95); border:1px solid #00f0ff; color:#e0e0e0; font-size:10px; pointer-events:none; opacity:0; transition:opacity 0.2s; border-radius:2px; box-shadow:0 0 15px rgba(0,240,255,0.1); }}
.controls {{ position:fixed; top:10px; left:10px; z-index:10; }}
.controls button {{ background:rgba(21,21,31,0.9); border:1px solid #00f0ff; color:#00f0ff; font-family:'Share Tech Mono',monospace; font-size:10px; padding:6px 12px; cursor:pointer; margin-right:4px; transition:all 0.3s; }}
.controls button:hover {{ background:rgba(0,240,255,0.1); box-shadow:0 0 10px rgba(0,240,255,0.2); }}
.legend {{ position:fixed; bottom:10px; left:10px; background:rgba(21,21,31,0.9); border:1px solid #445566; padding:10px; font-size:9px; color:#e0e0e0; }}
.legend-item {{ display:flex; align-items:center; margin-bottom:4px; }}
.legend-dot {{ width:8px; height:8px; border-radius:50%; margin-right:6px; }}
</style>
</head>
<body>
<div class="controls">
  <button onclick="resetZoom()">RESET</button>
  <button onclick="togglePhysics()">PHYSICS</button>
  <button onclick="exportSVG()">EXPORT SVG</button>
</div>
<div class="legend">
  <div class="legend-item"><div class="legend-dot" style="background:#ff0033"></div>Finding/Vulnerability</div>
  <div class="legend-item"><div class="legend-dot" style="background:#ff00ff"></div>Prediction/Hypothesis</div>
  <div class="legend-item"><div class="legend-dot" style="background:#00f0ff"></div>Asset/Target</div>
  <div class="legend-item"><div class="legend-dot" style="background:#ffaa00"></div>Technique/Attack</div>
  <div class="legend-item"><div class="legend-dot" style="background:#00ff88"></div>Mitigation/Defense</div>
  <div class="legend-item"><div class="legend-dot" style="background:#8800ff"></div>Knowledge/Pattern</div>
</div>
<div id="tooltip" class="tooltip"></div>
<svg id="graph"></svg>
<script>
const data = __GRAPH_JSON__;
const width = window.innerWidth, height = window.innerHeight;
const svg = d3.select("#graph").attr("width", width).attr("height", height);
const g = svg.append("g");
const zoom = d3.zoom().scaleExtent([0.1, 4]).on("zoom", e => g.attr("transform", e.transform));
svg.call(zoom);

const simulation = d3.forceSimulation(data.nodes)
  .force("link", d3.forceLink(data.links).id(d=>d.id).distance(80))
  .force("charge", d3.forceManyBody().strength(-200))
  .force("center", d3.forceCenter(width/2, height/2))
  .force("collision", d3.forceCollide().radius(d=>d.radius+5));

const link = g.append("g").attr("class","links").selectAll("line")
  .data(data.links).enter().append("line")
  .attr("class","link").attr("stroke","#445566").attr("stroke-width",1);

const node = g.append("g").attr("class","nodes").selectAll("circle")
  .data(data.nodes).enter().append("circle")
  .attr("class","node").attr("r",d=>d.radius)
  .attr("fill",d=>d.color).attr("stroke",d=>d.color).attr("stroke-width",1.5)
  .attr("stroke-opacity",0.6)
  .call(d3.drag().on("start",dragstarted).on("drag",dragged).on("end",dragended));

const tooltip = d3.select("#tooltip");
node.on("mouseover", (e,d) => {{
  tooltip.style("opacity",1).html(`<strong style="color:${{d.color}}">${{d.label}}</strong><br>Type: ${{d.node_type}}<br>Group: ${{d.group}}<br>Radius: ${{d.radius.toFixed(1)}}`)
    .style("left",(e.pageX+10)+"px").style("top",(e.pageY-10)+"px");
}}).on("mouseout", () => tooltip.style("opacity",0));

simulation.on("tick", () => {{
  link.attr("x1",d=>d.source.x).attr("y1",d=>d.source.y).attr("x2",d=>d.target.x).attr("y2",d=>d.target.y);
  node.attr("cx",d=>d.x).attr("cy",d=>d.y);
}});

function dragstarted(e,d) {{ if(!e.active) simulation.alphaTarget(0.3).restart(); d.fx=d.x; d.fy=d.y; }}
function dragged(e,d) {{ d.fx=e.x; d.fy=e.y; }}
function dragended(e,d) {{ if(!e.active) simulation.alphaTarget(0); d.fx=null; d.fy=null; }}
function resetZoom() {{ svg.transition().duration(750).call(zoom.transform, d3.zoomIdentity); }}
let physicsOn=true;
function togglePhysics() {{ physicsOn=!physicsOn; simulation.alphaTarget(physicsOn?0.3:0).restart(); }}
function exportSVG() {{
  const blob = new Blob([document.getElementById("graph").outerHTML], {{type:"image/svg+xml"}});
  const url = URL.createObjectURL(blob);
  const a = document.createElement("a"); a.href=url; a.download="biotekengine_hypergraph.svg"; a.click();
}}
</script>
</body>
</html>"##;

        template
            .replace("__TITLE__", title)
            .replace("__GRAPH_JSON__", graph_json)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct D3Graph {
    pub nodes: Vec<D3Node>,
    pub links: Vec<D3Link>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct D3Node {
    pub id: usize,
    pub label: String,
    pub group: i32,
    pub color: String,
    pub node_type: String,
    pub radius: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct D3Link {
    pub source: usize,
    pub target: usize,
    pub value: i32,
}
