use std::collections::{HashMap, HashSet, VecDeque};

struct Graph<'a> {
    map: HashMap<&'a str, HashSet<&'a str>>,
}

impl<'a> Graph<'a> {
    fn from(ids: &Vec<&'a str>) -> Self {
        let mut map = HashMap::<&str, HashSet<&str>>::new();

        for s in ids {
            let (id, rest) = s.split_once('-').unwrap();

            for p in rest.split(",") {
                map.entry(id).or_default().insert(p);
                map.entry(p).or_default().insert(id);
            }
        }

        Self { map }
    }

    fn manhatten_dists(&self, start: &'a str) -> HashMap<&'a str, i32> {
        let mut queue = VecDeque::from([start]);
        let mut dists = HashMap::from([(start, 0)]);

        while let Some(curr) = queue.pop_front() {
            let Some(connected) = self.map.get(curr) else {
                continue;
            };

            let d = dists[curr];

            for c in connected {
                if !dists.contains_key(c) {
                    dists.insert(c, d + 1);
                    queue.push_back(c);
                }
            }
        }

        dists
    }

    fn corners(&self) -> Vec<&'a str> {
        self.map
            .iter()
            .filter(|(_, v)| v.len() == 2)
            .map(|(k, _)| *k)
            .collect()
    }
}

pub fn solve(ids: Vec<&str>) -> Result<(i32, i32), ()> {
    let graph = Graph::from(&ids);

    let mut known_points = HashMap::new();
    known_points.insert("1", (47, 30));
    known_points.insert("2", (29, 59));
    known_points.insert("3", (56, 35));

    let corners = graph.corners();
    let mut corner_dists = HashMap::new(); // this is a map of maps
    for &c in &corners {
        corner_dists.insert(c, graph.manhatten_dists(c));
    }

    let c0 = corners[0];
    let mut other_dists: Vec<i32> = corners[1..].iter().map(|&c| corner_dists[c0][c]).collect();
    other_dists.sort();
    let (side1, side2) = (other_dists[0], other_dists[1]);

    let Some((k1_id, &(kx, ky))) = known_points.iter().next() else {
        return Err(());
    };
    let mut matched_corners: Vec<((i32, i32), &str)> = Vec::new();

    'outer: for (w, h) in [(side1, side2), (side2, side1)] {
        for &bottom_left in &corners {
            for &top_left in &corners {
                if bottom_left == top_left {
                    continue;
                }

                let dist_bl = corner_dists[bottom_left][k1_id];
                let dist_tl = corner_dists[top_left][k1_id];

                let sum_min = kx + ky - dist_bl;
                let diff_min = kx - ky + h - dist_tl;
                if (sum_min + diff_min) % 2 != 0 {
                    continue;
                }

                let min_x = (sum_min + diff_min) / 2;
                let min_y = sum_min - min_x;
                let max_x = min_x + w;
                let max_y = min_y + h;

                let box_coords = [
                    (min_x, min_y),
                    (min_x, max_y),
                    (max_x, min_y),
                    (max_x, max_y),
                ];

                let mut current_map = Vec::new();
                for &corner_id in &corners {
                    if let Some(&coord) = box_coords.iter().find(|&&(corner_x, corner_y)| {
                        known_points.iter().all(|(&known_id, &(px, py))| {
                            (corner_x - px).abs() + (corner_y - py).abs()
                                == corner_dists[corner_id][known_id]
                        })
                    }) {
                        current_map.push((coord, corner_id));
                    }
                }

                if current_map.len() == 4 {
                    matched_corners = current_map;
                    break 'outer;
                }
            }
        }
    }

    let (x1, y1) = known_points["1"];
    let d1 = graph.manhatten_dists("1")["2026"];

    for x in (x1 - d1)..=(x1 + d1) {
        let dy = d1 - (x - x1).abs();
        for y in [y1 - dy, y1 + dy] {
            let matches_known = known_points.iter().all(|(&kid, &(px, py))| {
                (x - px).abs() + (y - py).abs() == graph.manhatten_dists(kid)["2026"]
            });

            let matches_corners = matched_corners.iter().all(|&((cx, cy), cid)| {
                (x - cx).abs() + (y - cy).abs() == corner_dists[cid]["2026"]
            });

            if matches_known && matches_corners {
                return Ok((x, y));
            }
        }
    }

    Err(())
}
