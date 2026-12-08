use std::collections::{HashMap, HashSet};

use crate::{Action, ActionId, BuildError};

/// Return each action once, with dependencies before their consumers.
/// Input actions can arrive in any order. Independent nodes need no particular tie-break.
pub fn plan(actions: &[Action]) -> Result<Vec<ActionId>, BuildError> {
    let mut actions_map: HashMap<ActionId, &[ActionId]> = HashMap::new();
    for action in actions {
        // return duplicate error if the key already existed
        if actions_map.insert(action.id, action.deps).is_some() {
            return Err(BuildError::DuplicateAction(action.id));
        }
    }

    for action in actions {
        if let Some(&dep) = action.deps.iter().find(|&d| !actions_map.contains_key(d)) {
            return Err(BuildError::UnknownDependency {
                action: action.id,
                dependency: dep,
            });
        }
    }

    let mut order = vec![];

    let mut seen: HashSet<ActionId> = HashSet::new();
    let mut checked: HashSet<ActionId> = HashSet::new();

    if actions
        .iter()
        .any(|a| visit(&a.id, &mut seen, &mut checked, &actions_map, &mut order))
    {
        Err(BuildError::Cycle)
    } else {
        Ok(order)
    }
}

fn visit(
    id: &ActionId,
    seen: &mut HashSet<ActionId>,
    checked: &mut HashSet<ActionId>,
    actions_map: &HashMap<ActionId, &[ActionId]>,
    order: &mut Vec<ActionId>,
) -> bool {
    if checked.contains(id) {
        return false;
    }
    // insert returns false if the value already existed
    if !seen.insert(*id) {
        return true;
    }

    if actions_map
        .get(id)
        .copied()
        .expect("every action visited by DFS was validated before traversal")
        .iter()
        .any(|a| visit(a, seen, checked, actions_map, order))
    {
        return true;
    }

    seen.remove(id);
    checked.insert(*id);

    order.push(*id);

    false
}
