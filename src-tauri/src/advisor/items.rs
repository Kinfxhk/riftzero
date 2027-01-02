//! Patch-pinned shop rules shared by the planner, item-set writer and Ornn.
use serde::Deserialize;
use std::{
    collections::{HashMap, HashSet},
    sync::LazyLock,
};

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Catalog {
    groups: HashMap<String, Vec<u64>>,
    special: HashMap<u64, u64>,
    recipes: HashMap<u64, Vec<u64>>,
    purchases: HashSet<u64>,
    legendary: HashSet<u64>,
    evolving: HashSet<u64>,
    boots: HashSet<u64>,
    mayhem_only: HashSet<u64>,
    quests: Vec<Quest>,
    #[serde(skip)]
    exclusive: HashMap<u64, HashSet<u64>>,
}
#[derive(Deserialize)]
struct Quest {
    pick: u64,
    reward: u64,
    parts: Vec<u64>,
}
#[derive(PartialEq, Eq)]
enum State {
    Incomplete,
    Assembling,
    Completed,
}
impl Quest {
    fn state(&self, inventory: &[u64]) -> State {
        if inventory.contains(&self.reward) {
            State::Completed
        } else if self.parts.iter().any(|i| inventory.contains(i)) {
            State::Assembling
        } else {
            State::Incomplete
        }
    }
}
static ITEMS: LazyLock<Catalog> = LazyLock::new(|| {
    let mut c: Catalog =
        serde_json::from_str(include_str!("item-groups.json")).expect("verified shop metadata");
    for members in c.groups.values() {
        for &id in members {
            c.exclusive.entry(id).or_default().extend(members);
        }
    }
    c
});
pub(crate) fn buy_id(id: u64) -> u64 {
    ITEMS.special.get(&id).copied().unwrap_or(id)
}
pub(crate) fn purchase(id: u64, mayhem: bool) -> bool {
    ITEMS.purchases.contains(&id) && (mayhem || !ITEMS.mayhem_only.contains(&id))
}
pub(crate) fn legendary(id: u64) -> bool {
    ITEMS.legendary.contains(&id)
}
pub(crate) fn masterwork(id: u64) -> bool {
    legendary(id) && !ITEMS.evolving.contains(&id)
}
pub(crate) fn boot(id: u64) -> bool {
    ITEMS.boots.contains(&id)
}
pub(crate) fn tier_two(id: u64) -> bool {
    matches!(id, 3006 | 3008 | 3009 | 3020 | 3047 | 3111 | 3158) && boot(id)
}
pub(crate) fn completed(id: u64) -> bool {
    legendary(id) || ITEMS.quests.iter().any(|q| q.reward == id)
}
pub(crate) fn quest_done(pick: u64, inventory: &[u64]) -> bool {
    ITEMS
        .quests
        .iter()
        .any(|q| q.pick == pick && q.state(inventory) == State::Completed)
}
pub(super) fn component(part: u64, id: u64) -> bool {
    ITEMS
        .recipes
        .get(&id)
        .is_some_and(|r| r.iter().any(|i| *i == part || component(part, *i)))
}
fn consume(id: u64, stock: &mut Vec<u64>, used: &mut Vec<u64>) {
    if let Some(recipe) = ITEMS.recipes.get(&id) {
        for part in recipe {
            if let Some(i) = stock.iter().position(|x| x == part) {
                used.push(stock.remove(i));
            } else {
                consume(*part, stock, used)
            }
        }
    }
}
pub(crate) struct Purchase {
    pub inventory: Vec<u64>,
    pub consumed: Vec<u64>,
    pub fits: bool,
}

/// Opening purchases form their own block. Keep repeated components and
/// potions, but enforce unique groups even for a cached starter list.
pub(crate) fn opening(ids: Vec<u64>, owned: &[u64], picks: &[u64], mayhem: bool) -> Vec<u64> {
    let mut stock = owned.to_vec();
    ids.into_iter()
        .map(buy_id)
        .filter(|&id| {
            if stock.contains(&id) {
                // Health Potions share a stack but exclude Refillable Potion.
                return purchase(id, mayhem) && (id == 2003 || !ITEMS.exclusive.contains_key(&id));
            }
            let Some(tx) = simulate(&stock, id, picks, mayhem) else {
                return false;
            };
            stock = tx.inventory;
            true
        })
        .collect()
}
/// A boot replacement must coexist with all five finished items. Quest
/// assembly exceptions are only valid on the way to the final inventory.
pub(crate) fn boot_swap(kept: &[u64], id: u64, picks: &[u64], mayhem: bool) -> bool {
    let canonical = kept.iter().copied().map(buy_id).collect::<Vec<_>>();
    canonical.len() == 5
        && canonical.iter().all(|i| completed(*i))
        && legendary(id)
        && !ITEMS
            .exclusive
            .get(&id)
            .is_some_and(|group| canonical.iter().any(|i| group.contains(i)))
        && simulate(&canonical, id, picks, mayhem)
            .is_some_and(|tx| tx.fits && tx.inventory.len() == 6 && tx.inventory.contains(&id))
}

/// Check the post-recipe inventory. Only distinct pieces of the same active
/// quest may coexist, and its reward immediately closes that exception.
pub(crate) fn simulate(stock: &[u64], id: u64, picks: &[u64], mayhem: bool) -> Option<Purchase> {
    if !purchase(id, mayhem) || stock.contains(&id) {
        return None;
    }
    let mut inventory = stock.to_vec();
    let mut consumed = Vec::new();
    consume(id, &mut inventory, &mut consumed);
    let quest = ITEMS.quests.iter().find(|q| q.parts.contains(&id));
    if quest.is_some_and(|q| q.state(&inventory) == State::Completed) {
        return None;
    }
    let active = quest.filter(|q| mayhem && picks.contains(&q.pick));
    if let Some(blocked) = ITEMS.exclusive.get(&id)
        && inventory
            .iter()
            .any(|i| blocked.contains(i) && !active.is_some_and(|q| q.parts.contains(i)))
    {
        return None;
    }
    inventory.push(id);
    // The last constituent needs space before a quest exchanges the pieces.
    let fits = inventory.len() <= 6;
    if let Some(q) = active
        && q.parts.iter().all(|i| inventory.contains(i))
    {
        inventory.retain(|i| !q.parts.contains(i));
        inventory.push(q.reward);
    }
    Some(Purchase {
        inventory,
        consumed,
        fits,
    })
}
