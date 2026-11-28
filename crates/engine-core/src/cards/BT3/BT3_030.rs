//! BT3-030 Leopardmon（ドゥフトモン） — Blue Digimon, Lv.6, DP 11000, play cost 12, Mega,
//! [Holy Warrior]/[Royal Knight], Data.
//! Digivolve: Lv.5 Blue: Cost 4.
//! Effect: [When Digivolving] You may play 1 level 4 or lower digivolution card of 1 of your
//!         Digimon cards as another Digimon without paying its memory cost.
//!         [Your Turn] All of your level 4 or lower Digimon gain ＜Jamming＞. (This Digimon can't
//!         be deleted in battles against Security Digimon.)
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_030::PLAY_GATE;
use crate::decision::prompt::catalog::bt3_030::UNDER_PICK;

/// The eligible under-cards of `inst` as (stack index, card) — the pick list.
fn eligible_under_cards(ctx: &Ctx, inst: InstanceRead<'_>) -> Vec<(usize, CardId)> {
    inst.under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| {
            d.printed_card_type() == CardType::Digimon && d.printed_level().matches(|l| l <= 4)
        })
        .map(|(pos, source_id, _d)| (pos, source_id.to_string()))
        .collect()
}

fn when_digivolving_play_under(ctx: &ActivationCtx) -> RunResult {
    let cands: Vec<(Iid, usize, CardId)> = digimon_instances(ctx, Filter::your_digimon())
        .flat_map(|inst| {
            eligible_under_cards(ctx, inst)
                .into_iter()
                .map(move |(slot, card)| (inst.iid(), slot, card))
        })
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_GATE, |ctx| {
        let picked = ctx.for_play(
            ctx.controller,
            CardZone::Under,
            ctx.choose_under_locations_prompt(
                &cands
                    .iter()
                    .map(|&(ref host, position, _)| (host.clone(), position))
                    .collect::<Vec<_>>(),
                (1, 1),
                &UNDER_PICK,
            ),
        )?;
        let Some(selected) = picked.first().cloned() else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::PlayUnderCardAsDigimon {
            card: selected,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "BT3-030",
    name: "ドゥフトモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] You may play 1 level 4 or lower digivolution card of 1 of your Digimon cards as another Digimon without paying its memory cost.",
            "【進化時】自分のデジモン1体の進化元のLv.4以下のデジモンカード1枚を、コストを支払わずに別のデジモンとして登場できる。",
            "【進化時】我方1隻數碼寶貝的進化元中1張Lv.4以下的數碼寶貝卡，可不耗費消耗值並作為新的數碼寶貝登場。",
            "【进化时】可以选择我方1只数码宝贝的进化源中1张等级不高于Lv.4的数码宝贝卡牌，不支付费用将其作为另1只数码宝贝登场。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving_play_under(ctx),
        },
    )],
    persistent: &[Persistent {
        // "All of your level 4 or lower Digimon" — a top-def-only filter → `Scope::YourMatching`.
        active_at: ActiveAt::Top,
        scope: Scope::YourMatching(|d| d.is_digimon() && d.is_level_at_most(4)),
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Jamming)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static UNDER4: CardDef = CardDef {
        number: "T-UNDER4",
        name: "Under4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static LV3: CardDef = CardDef {
        number: "T-LV3",
        name: "Lv3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static LV6: CardDef = CardDef {
        number: "T-LV6",
        name: "Lv6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Digivolving]: digivolve onto a stack whose under-card is a Lv.4 → gate yes, pick the
    // host (the new Leopardmon stack), pick the Lv.4 under-card, play it free as a new Digimon.
    #[test]
    fn when_digivolving_plays_a_lv4_under_card_for_free() {
        let reg = Registry::new(vec![&CARD, &BASE5, &UNDER4, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4; // pays the cost-4 digivolve
        g.next_iid = 50;
        // [UNDER4, BASE5] — the Lv.4 is a digivolution card under the Lv.5 base.
        g.players[0].battle.push(inst(1, &["T-UNDER4", "T-BASE5"]));
        g.players[0].hand = vec!["BT3-030".into()];
        g.players[0].deck = vec!["T-FILL".into()]; // §8-1-3 draw
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![1])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let host = c.players[0].battle.iter().find(|i| i.iid == 1).unwrap();
        assert_eq!(
            host.stack(),
            vec!["T-BASE5", "BT3-030"],
            "the Lv.4 under-card left"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-UNDER4".to_string()]),
            "the Lv.4 was played as a new Digimon"
        );
    }

    // No eligible under-card ⇒ no gate (whole effect skipped).
    #[test]
    fn no_eligible_under_card_skips_the_gate() {
        let reg = Registry::new(vec![&CARD, &BASE5, &FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-BASE5"])); // no under-cards
        g.players[0].hand = vec!["BT3-030".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::Idle,
            "no eligible under-card ⇒ no decision"
        );
    }

    // [Your Turn]: every YOUR Lv.4-or-lower Digimon gains ＜Jamming＞ while Leopardmon is in play;
    // a Lv.6 does not, and the grant lapses on the opponent's turn.
    #[test]
    fn your_turn_grants_jamming_to_low_levels() {
        let reg = Registry::new(vec![&CARD, &LV3, &LV6]);
        let mut g = Game::new();
        g.turn = 0; // your turn
        g.players[0].battle.push(inst(1, &["BT3-030"])); // Leopardmon
        g.players[0].battle.push(inst(2, &["T-LV3"])); // Lv.3 — gains
        g.players[0].battle.push(inst(3, &["T-LV6"])); // Lv.6 — does not
        g.players[1].battle.push(inst(4, &["T-LV3"])); // opponent's Lv.3 — "your" only
        assert!(crate::has_keyword(&g, &reg, 2, Property::Jamming));
        assert!(!crate::has_keyword(&g, &reg, 3, Property::Jamming));
        assert!(!crate::has_keyword(&g, &reg, 4, Property::Jamming));
        // Opponent's turn → [Your Turn] grant inactive.
        g.turn = 1;
        assert!(!crate::has_keyword(&g, &reg, 2, Property::Jamming));
    }
}
