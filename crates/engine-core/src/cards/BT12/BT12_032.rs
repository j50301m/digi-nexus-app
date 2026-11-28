//! BT12-032 AncientMermaimon（エンシェントマーメイモン） — Blue Digimon, Lv.6, DP 13000, play cost 13, Mega,
//!          [Ancient Aquabeast]/[Ten Warriors], Data.
//! Digivolve: Blue Lv.5: Cost 5.
//! Effect: [When Digivolving] You may play 1 blue Digimon card with the [Hybrid] trait, or with [Aqua]
//!         or [Sea Animal] in one of its traits, from 1 of your blue Digimon's digivolution cards
//!         without paying the cost.
//!         [On Deletion] You may play 1 blue level 4 or lower Digimon card with the [Hybrid] trait from
//!         your hand without paying the cost.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_032::PLAY_HAND_GATE;
use crate::decision::prompt::catalog::bt12_032::PLAY_UNDER_GATE;
use crate::decision::prompt::catalog::bt12_032::PLAY_UNDER_PICK;

/// "blue Digimon with [Hybrid] trait, or [Aqua]/[Sea Animal] in its traits".
fn eligible_under(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Blue)
        // 「特徴に「ハイブリッド体」か「水棲」を含む」
        && (crate::card_query::catalog::bt12_032::TRAIT_CONTAINS_1.matches(&d) || has_aqua_trait(&d, &crate::card_query::catalog::bt12_032::TRAIT_CONTAINS_2))
}

/// `(host, stack_index, card)` for every eligible under-card sitting below the top of one of the
/// controller's BLUE battle-area Digimon.
fn under_candidates(ctx: &Ctx) -> Vec<(Iid, usize, CardId)> {
    let mut out = Vec::new();
    for inst in digimon_instances(ctx, Filter::your_digimon()) {
        if !ctx
            .game
            .effective_colors(ctx.registry, &inst.iid())
            .contains(&Color::Blue)
        {
            continue; // host must be a blue Digimon
        }
        for (i, source_id, d) in inst.under_cards_with_ids(ctx.registry) {
            if eligible_under(d) {
                out.push((inst.iid(), i, source_id.to_string()));
            }
        }
    }
    out
}

fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    let cands = under_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLAY_UNDER_GATE, |ctx| {
        let Some(selected) = ctx
            .for_play(
                ctx.controller,
                CardZone::Under,
                ctx.choose_under_locations_prompt(
                    &cands
                        .iter()
                        .map(|&(ref host, position, _)| (host.clone(), position))
                        .collect::<Vec<_>>(),
                    (1, 1),
                    &PLAY_UNDER_PICK,
                ),
            )?
            .first()
            .cloned()
        else {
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

fn blue_lv4_hybrid(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_colors().contains(&Color::Blue)
        && d.is_level_at_most(4)
        && crate::card_query::catalog::bt12_032::TRAIT_EXACT_1.matches(&d)
}

fn on_deletion(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], blue_lv4_hybrid, &PLAY_HAND_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT12-032",
    name: "エンシェントマーメイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(13000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 5,
        ..DigivolveReq::EMPTY
    }],
    traits: &[
        crate::TypeTrait::ANCIENT_AQUABEAST,
        crate::TypeTrait::TEN_WARRIORS,
    ],
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] You may play 1 blue Digimon card with the [Hybrid] trait, or with [Aqua] or [Sea Animal] in one of its traits, from 1 of your blue Digimon's digivolution cards without paying the cost.",
                "【進化時】青の自分のデジモンの進化元から、特徴に「ハイブリッド体」か「水棲」を含む青のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方藍色數碼寶貝的進化元中，1張含有「混合體」或「水棲」特徵的藍色數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方蓝色数码宝贝的进化源中，不支付费用登场1张特征中包含“混合体”或“水栖”的蓝色数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Deletion]",
                "【消滅時】",
                "【消滅時】",
                "【消灭时】",
            )),
            text: PromptText::new(
                "[On Deletion] You may play 1 blue level 4 or lower Digimon card with the [Hybrid] trait from your hand without paying the cost.",
                "【消滅時】自分の手札から、特徴に「ハイブリッド体」を持つ青のLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【消滅時】從我方手牌中，1張擁有「混合體」特徵藍色Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【消灭时】可以从我方的手牌中，不支付费用登场1张拥有“混合体”特征且等级不高于Lv.4的蓝色数码宝贝卡牌。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::OnDeletion,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_deletion(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    static BLUE_HOST: CardDef = CardDef {
        number: "T-BH",
        name: "BlueHostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A blue [Aqua] under-card (eligible to play).
    static AQUA_UNDER: CardDef = CardDef {
        number: "T-AQ",
        name: "Aquamon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::AQUATIC],
        ..CardDef::EMPTY
    };
    // A blue Lv.4 [Hybrid] hand card (eligible for the on-deletion play).
    static HYBRID4: CardDef = CardDef {
        number: "T-HY4",
        name: "Hybrid4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        attribute: Attribute::Unknown,
        form: Form::Hybrid,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // [When Digivolving]: play a blue [Aqua] under-card (from a blue host) as a fresh free Digimon.
    #[test]
    fn digivolving_plays_eligible_under_card() {
        let reg = Registry::new(vec![&CARD, &BLUE5, &BLUE_HOST, &AQUA_UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 5;
        g.next_iid = 50;
        // Source = blue Lv.5 → AncientMermaimon (iid 1). A separate blue host with an [Aqua] under-card.
        g.players[0].battle.push(inst(1, &["T-B5"], false));
        g.players[0].battle.push(inst(2, &["T-AQ", "T-BH"], false)); // under = T-AQ
        g.players[0].hand = vec!["BT12-032".into()];
        g.players[0].deck = vec!["T-B5".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack() == vec!["T-AQ".to_string()]),
            "the blue [Aqua] under-card was played as a fresh Digimon"
        );
    }

    // [On Deletion]: lose a battle, then play a blue Lv.4 [Hybrid] from hand for free.
    #[test]
    fn on_deletion_plays_blue_lv4_hybrid() {
        static BIG: CardDef = CardDef {
            number: "T-BIG",
            name: "Bigmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(7),
            dp: CardNumber::new(17000),
            play_cost: CardNumber::new(17),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HYBRID4, &BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 3;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-032"], false));
        g.players[0].hand = vec!["T-HY4".into()];
        g.players[1].battle.push(inst(20, &["T-BIG"], true)); // a legal attack target that wins
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(20),
        });
        let mut opted = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            if crate::card_test_choices::has_offered_selection(&e) && (!opted) {
                opted = true;
            }
            r = match kind {
                DecisionKind::YesNo if !opted => {
                    opted = true;
                    e.answer_choice(Answer::Bool(true)) // opt in to play the Hybrid on deletion
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "AncientMermaimon lost the battle"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-HY4")),
            "blue Lv.4 [Hybrid] played from hand for free on deletion"
        );
    }
}
