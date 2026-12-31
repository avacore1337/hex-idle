//! What somebody has bought at the shrine after so many relics.
use hex_core::GameData;

/// Always first.
const FIRST: &str = "blessing lumber_mill masons_yard smelter";
/// For short runs, one level for each time it is named, from the centre outwards.
const QUICK: &str = "supplies windmill more_timber more_stone more_metal supplies free_claims \
    better_mills better_yards more_timber more_stone cheaper_churches longer_sight more_food \
    scouts better_smelters more_metal cheap_lumberjacks cheap_quarries wooded_slopes supplies \
    more_storage core_warehouse town_hall free_claims cheap_claims good_boots sharp_spades \
    big_supplies bridge steady_timber steady_stone steady_metal more_timber more_stone tavern \
    cheap_mines better_mills better_yards cheap_core steady_timber steady_stone more_metal \
    cheap_claims better_windmills steady_metal swimming marching_orders big_supplies";
/// For long ones, with many churches.
const DEEP: &str = "windmill cheaper_churches more_timber more_stone more_metal more_storage \
    supplies cheaper_churches more_faith better_mills better_yards core_warehouse longer_sight \
    scouts more_food cheap_warehouses cheaper_churches more_faith tavern better_smelters \
    more_storage cheap_lumberjacks cheap_quarries town_hall cheap_claims more_relics bridge \
    more_faith steady_timber steady_stone steady_metal wooded_slopes cheap_mines more_timber \
    more_stone cheaper_churches better_mills better_yards sharp_spades field_church hymns \
    steady_storage steady_timber steady_stone much_more_faith cheap_claims";

/// As many of these as the relics pay for, and what is left.
pub fn basket(data: &GameData, deep: bool, mut relics: u32) -> (Vec<(&'static str, u16)>, u32) {
    let order = if deep { DEEP } else { QUICK };
    let mut have: Vec<(&'static str, u16)> = Vec::new();
    for id in FIRST.split_whitespace().chain(order.split_whitespace()) {
        let Some((id, upgrade)) = data.upgrades.get_key_value(id) else {
            continue;
        };
        let at = have.iter().position(|(other, _)| other == id);
        let level = at.map_or(0, |at| have[at].1);
        let Some(&cost) = upgrade.costs.get(usize::from(level)) else {
            continue;
        };
        if cost > relics {
            break;
        }
        relics -= cost;
        match at {
            Some(at) => have[at].1 += 1,
            None => have.push((Box::leak(id.clone().into_boxed_str()), 1)),
        }
    }
    (have, relics)
}
