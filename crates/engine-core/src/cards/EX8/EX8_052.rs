//! EX8-052 Cyberdramon (X Antibody)（サイバードラモンX抗体） — Digimon / Black / Lv.5 / DP 9000 / play cost 9 / Ultimate /
//!   Vaccine / [Cyborg]·[X Antibody].
//! Digivolve: Black Lv.4: Cost 3.
//! [Special Digivolution Condition] [Digivolve] [Cyberdramon]: Cost 0.
//! [Effect]
//!   [When Digivolving] If [Cyberdramon] or [X Antibody] is in this Digimon's digivolution cards, you
//!     may place 1 Option card with the [Device] trait from your hand or trash in the battle area.
//!   [When Digivolving] By trashing 1 of your Option cards in the battle area, ＜De-Digivolve 2＞ 1 of
//!     your opponent's Digimon.
//! [Inherited]
//!   [When Attacking] [Once Per Turn] By trashing 1 of your Option cards in the battle area, trash your
//!     opponent's top security card.
//! [Security] (none)
//! Q&A:
//!   Q3934 — MULTIPLE effects trigger when this card digivolves; they trigger SIMULTANEOUSLY, so the
//!           player chooses the activation order. → the two [When Digivolving] boxes are TWO separate
//!           effect entries (each its own trigger), NOT one merged box.
//!   Q3935 — "trash 1 of your Option cards in the battle area" trashes an Option that was PLACED by a
//!           "place this card in the battle area" effect (a battle-area Option instance, §16-17).
//!
//! References: Q1827, §15-7, §15-7-4, §15-7-5, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex8_052::DEDIG_GATE;
use crate::decision::prompt::catalog::ex8_052::DEDIG_PICK;
use crate::decision::prompt::catalog::ex8_052::PLACE_GATE;
use crate::decision::prompt::catalog::ex8_052::PLACE_PICK;
use crate::decision::prompt::catalog::ex8_052::SEC_GATE;
use crate::decision::prompt::catalog::ex8_052::TRASH_OPTION_DEDIG_PICK;
use crate::decision::prompt::catalog::ex8_052::TRASH_OPTION_SEC_PICK;

/// Whether a card NAMED [Cyberdramon] or NAMED [X Antibody] sits among `me`'s digivolution cards (the
/// under-cards, below the active top).
///
/// BOTH brackets are bare, so both are §2-3-1-2 exact NAME references — Q1827 rules on this exact
/// "if [X] or [X Antibody] is in this Digimon's digivolution cards" wording that a card carrying the
/// [X-Antibody] TRAIT does NOT count; only a card whose NAME is [X Antibody] does.
fn cyberdramon_or_xa_in_digivolution(ctx: &Ctx, me: Iid) -> bool {
    name_in_under_cards(
        ctx,
        me.clone(),
        &crate::card_query::catalog::ex8_052::NAME_EXACT_1,
    ) || name_in_under_cards(ctx, me, &crate::card_query::catalog::ex8_052::NAME_EXACT_2)
}

/// A [Device]-trait Option card.
fn device_option(d: LiveCard<'_>) -> bool {
    d.is_option_card() && crate::card_query::catalog::ex8_052::TRAIT_EXACT_1.matches(&d)
}

/// The controller's battle-area Option instances (a placed battle-area Option, Q3935).
fn battle_area_options(ctx: &Ctx) -> Vec<Iid> {
    ctx.game
        .battle(ctx.controller)
        .filter(|i| ctx.game.is_battle_option(ctx.registry, &i.iid()))
        .map(|i| i.iid())
        .collect()
}

/// effect[0] `[When Digivolving]`: if [Cyberdramon]/[X Antibody] is in the dv cards, you may place 1
/// [Device] Option from hand or trash in the battle area.
fn place_device_option(ctx: &ActivationCtx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !cyberdramon_or_xa_in_digivolution(ctx, me) {
        return Ok(Outcome::Nothing);
    }
    let p = ctx.controller;
    // Combined hand+trash [Device]-Option pool, tagged by source zone.
    let mut cands: Vec<(Zone, usize, CardId)> = Vec::new();
    {
        for (i, c) in ctx.game.own_hand().iter().enumerate() {
            if ctx.registry.get(c).is_some_and(device_option) {
                cands.push((Zone::Hand, i, c.clone()));
            }
        }
        for (i, c) in ctx.game.trash(p).iter().enumerate() {
            if ctx.registry.get(c).is_some_and(device_option) {
                cands.push((Zone::Trash, i, c.clone()));
            }
        }
    }
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&PLACE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, c)| c.clone()).collect();
        let zones: Vec<CardZone> = cands
            .iter()
            .map(|(z, _, _)| match z {
                Zone::Trash => CardZone::Trash,
                _ => CardZone::Hand,
            })
            .collect();
        let Some(&j) = ctx
            .pick_from_cards_zoned_prompt(opts, zones, 1, 1, &PLACE_PICK)?
            .first()
        else {
            return Ok(Outcome::Nothing);
        };
        let Some((zone, index, _)) = cands.get(j) else {
            return Ok(Outcome::Nothing);
        };
        let op = match zone {
            Zone::Trash => Op::PlaceOptionFromTrashInBattle {
                player: p,
                index: *index,
            },
            _ => Op::PlaceOptionFromHandInBattle {
                player: p,
                hand_index: *index,
            },
        };
        Ok(Outcome::Sequence(vec![op]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// effect[1] `[When Digivolving]`: by trashing 1 of your battle-area Options, ＜De-Digivolve 2＞ 1
/// opponent Digimon.
const TRASH_OPTION_DEDIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&DEDIG_GATE),
    payment: CostPlan::One(CostPart::TrashBattleOptions {
        count: 1,
        candidates: |ctx| {
            // §15-7-2: no battle-area Option ⇒ the cost is unpayable. §15-7-4: paying is the player's choice.
            // §15-7-5: whether the opponent has a Digimon to ＜De-Digivolve＞ is read after the cost.
            let options = battle_area_options(ctx);
            if options.is_empty() {
                return Vec::new();
            }
            options
        },
        prompt: &TRASH_OPTION_DEDIG_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-7-2: the ＜De-Digivolve＞ target is chosen only once the cost was actually paid.
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 2,
        }]))
    }),
});

/// Inherited `[When Attacking][Once Per Turn]`: by trashing 1 of your battle-area Options, trash the
/// opponent's top security card.
const INHERITED_TRASH_OPTION_TRASH_SECURITY_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&SEC_GATE),
    payment: CostPlan::One(CostPart::TrashBattleOptions {
        count: 1,
        candidates: |ctx| {
            let options = battle_area_options(ctx);

            // §15-7-2: no battle-area Option ⇒ the cost is unpayable. §15-7-4: paying is the player's choice.
            // §15-7-5: whether the opponent still has a security card is read after the cost.
            if options.is_empty() {
                return Vec::new();
            }
            options
        },
        prompt: &TRASH_OPTION_SEC_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let opp = 1 - ctx.controller;

        Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
            player: opp,
            n: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX8-052",
    name: "サイバードラモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(9000),
    play_cost: CardNumber::new(9),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Cyberdramon]: Cost 0 (bare-name exact, §2-3-1-2).
        DigivolveReq {
            cost: 0,
            name_exact: Some("サイバードラモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] By trashing 1 of your Option cards in the battle area, trash your opponent's top security card.",
                "【アタック時】[ターンに1回]バトルエリアの自分のオプションカード1枚を破棄することで、相手のセキュリティを上から1枚破棄する。",
                "【攻擊時】［每回合1次］廢除我方1張戰鬥區的行動卡，並從對方安全區最上面廢除1張卡片。",
                "【攻击时】[每回合1次]可丢弃我方战斗区中的1张选项卡牌，并丢弃对方安防区最上方的1张卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If [Cyberdramon] or [X Antibody] is in this Digimon's digivolution cards, you may place 1 Option card with the [Device] trait from your hand or trash in the battle area.",
                "【進化時】このデジモンの進化元に「サイバードラモン」/「X抗体」があるなら、自分の手札/トラッシュから、特徴に「デヴァイス」を持つオプションカード1枚をバトルエリアに置ける。",
                "【進化時】若此數碼寶貝的進化元中有「電子龍獸」/「X抗體」，從我方手牌/廢卡區中，可將1張擁有「裝置」特徵的行動卡放置在戰鬥區。",
                "【进化时】若此数码宝贝的进化源中存在“电子龙兽”/“X抗体”，则可以从我方的手牌/废弃区中，将1张拥有“装置”特征的选项卡牌置于战斗区中。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] By trashing 1 of your Option cards in the battle area, ＜De-Digivolve 2＞ 1 of your opponent's Digimon.",
                "【進化時】バトルエリアの自分のオプションカード1枚を破棄することで、相手のデジモン1体を≪退化2≫。",
                "【進化時】廢除我方1張戰鬥區的行動卡，並將對方1隻數碼寶貝《退化2》。",
                "【进化时】可丢弃我方战斗区中的1张选项卡牌，并将对方的1只数码宝贝《退化2》。",
            ),
        },
    ],
    effects: &[
        // effect[0] [When Digivolving] place a [Device] Option from hand/trash.
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| place_device_option(ctx),
            },
        ),
        // effect[1] [When Digivolving] (SEPARATE trigger, Q3934) trash Option → ＜De-Digivolve 2＞.
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &TRASH_OPTION_DEDIGIVOLVE_STAGES,
            },
        ),
        // inherited [When Attacking][Once Per Turn] trash Option → trash opp top security.
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                stages: &INHERITED_TRASH_OPTION_TRASH_SECURITY_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [Device] Option (the placeable / trashable Option).
    static DEVICE_OPT: CardDef = CardDef {
        number: "T-DEV",
        name: "Devicemon",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        traits: &[crate::TypeTrait::DEVICE],
        ..CardDef::EMPTY
    };
    // A Black Lv.4 base (with [Cyberdramon] in the dv cards) to digivolve onto.
    static CYBER4: CardDef = CardDef {
        number: "T-CYB4",
        name: "サイバードラモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };
    // A plain Black Lv.4 base (NO [Cyberdramon]/[X Antibody]) → effect[0] gate fails.
    static PLAIN4: CardDef = CardDef {
        number: "T-P4",
        name: "Plainfourmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A card literally NAMED "X Antibody" (the BT9-109 shape), carrying NO [X-Antibody] trait — the
    // §2-3-1-2 POSITIVE fixture (placed as a bottom digivolution card).
    static XA_NAMED: CardDef = CardDef {
        number: "T-XANAME",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    // The mirror image: the [X-Antibody] TRAIT but named neither [Cyberdramon] nor [X Antibody] — the
    // §2-3-1-2 NEGATIVE fixture (Q1827).
    static XA_TRAIT_ONLY: CardDef = CardDef {
        number: "T-XATRAIT",
        name: "Traitmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    // An opponent Digimon with a tall stack to ＜De-Digivolve＞.
    static OPP_TOP: CardDef = CardDef {
        number: "T-OT",
        name: "Opptopmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OU",
        name: "Oppundermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.6 host so the inherited box is live (buried).
    static HOST6: CardDef = CardDef {
        number: "T-H6",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 9;
        g.next_iid = 60;
        g
    }

    // effect[0] via a real Digivolve on the [Cyberdramon] special (cost-0) line: with [Cyberdramon] in
    // the dv cards, place a [Device] Option from hand into the battle area. REVERT-PROOF via the
    // committed board. Q3934: EX8-052 has TWO `[When Digivolving]` boxes, so every digivolve raises a
    // `ChoosePendingEffect`; `Number(2)` = "process in default queue order, ask each gate" (the whole
    // remaining batch, not just this one item). effect[0] has just placed a battle-area Option, so
    // effect[1]'s cost is payable and it offers its own gate — declined here.
    #[test]
    fn places_device_option_from_hand_when_gate_met() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &CYBER4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-CYB4"]));
        g.players[0].hand = vec!["EX8-052".into(), "T-DEV".into()];
        g.players[0].deck = vec!["T-CYB4".into()]; // §8-1-3 bonus draw (a non-Device filler)
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(0), // ChooseMode: the [Cyberdramon] line (cost 0, the cheaper of [0, 3])
                Answer::Number(2), // ChoosePendingEffect: process both boxes in queue order
                Answer::Indices(vec![0]), // effect[0]'s place gate
                Answer::Indices(vec![0]), // the lone [Device] Option
                Answer::Bool(false), // effect[1]: decline its §15-7-4 gate (this test is about effect[0])
            ],
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-DEV")),
            "the [Device] Option entered the battle area"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-DEV"),
            "left the hand"
        );
    }

    // effect[0] REVERT-PROOF via a real Digivolve on the plain printed line: without [Cyberdramon]/
    // [X Antibody] in the dv cards, the place gate fails → no placement even though a [Device] Option
    // is in hand.
    #[test]
    fn no_place_when_gate_fails() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &PLAIN4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-P4"])); // plain source → gate fails, single line, no ChooseMode
        g.players[0].hand = vec!["EX8-052".into(), "T-DEV".into()];
        g.players[0].deck = vec!["T-P4".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // Both `[When Digivolving]` boxes are queued (Q3934), but neither has anything activatable
            // (no Cyberdramon/XA source, no battle-area Option) — the whole digivolve resolves with NO
            // decision at all, not even a `ChoosePendingEffect` menu (that only appears when at least
            // one queued item is actually activatable).
            &[Answer::Number(2)],
        );
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-DEV"),
            "no [Cyberdramon]/[X Antibody] in dv cards → the place gate fails, stays in hand"
        );
    }

    /// Drive effect[0] directly over a stack of `under…` + EX8-052 on top, with one [Device] Option
    /// in hand, and return whether the place actually happened.
    fn places_over_under_cards(reg: &Registry, under: &[&str]) -> bool {
        let mut g = base_game();
        let mut stack: Vec<&str> = under.to_vec();
        stack.push("EX8-052");
        g.players[0].battle.push(inst(1, &stack));
        g.players[0].hand = vec!["T-DEV".into()];
        let answers = [Answer::Optional(Some(Box::new(Answer::Indices(vec![0]))))];
        let ctx = (Ctx::test_new(
            &g,
            reg,
            Some(1),
            Some("EX8-052".into()),
            0,
            crate::LiveEvent::Digivolved {
                iid: 1,
                dna: false,
                from_trash: false,
                by_effect: false,
                levels: None,

                source_was_digimon: false,
            },
            When::WhenDigivolving,
            None,
            None,
            None,
            &answers,
            0,
        ))
        .test_activation();
        match place_device_option(&ctx).expect("no pause") {
            crate::OutcomeData::Sequence(ops) => ops
                .iter()
                .any(|o| matches!(o, crate::OpData::PlaceOptionFromHandInBattle { .. })),
            crate::OutcomeData::Nothing => false,
            other => panic!("unexpected outcome {other:?}"),
        }
    }

    // §2-3-1-2 / Q1827, POSITIVE half: an under-card whose NAME is [X Antibody] (carrying no
    // [X-Antibody] trait) satisfies the gate → the [Device] Option is placed.
    #[test]
    fn x_antibody_named_under_card_opens_the_place_gate() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &XA_NAMED, &PLAIN4]);
        assert!(
            places_over_under_cards(&reg, &["T-XANAME", "T-P4"]),
            "a card NAMED [X Antibody] satisfies the gate"
        );
    }

    // §2-3-1-2 / Q1827, NEGATIVE half: an under-card carrying only the [X-Antibody] TRAIT (named
    // neither [Cyberdramon] nor [X Antibody]) does NOT satisfy the gate → nothing is placed.
    #[test]
    fn x_antibody_trait_only_under_card_keeps_the_place_gate_shut() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &XA_TRAIT_ONLY]);
        assert!(
            !places_over_under_cards(&reg, &["T-XATRAIT"]),
            "the [X-Antibody] TRAIT does not satisfy the [X Antibody] name bracket (Q1827)"
        );
    }

    // effect[1] via a real Digivolve on the plain printed line (so effect[0]'s gate fails silently and
    // this test isolates effect[1]): by trashing a battle-area Option, ＜De-Digivolve 2＞ an opponent
    // Digimon.
    #[test]
    fn trash_option_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &OPP_TOP, &OPP_UNDER, &PLAIN4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-P4"])); // no Cyberdramon/XA → effect[0] gate fails
        g.players[0]
            .battle
            .push(inst(2, &["T-DEV"]).with_effect_placement()); // a placed battle-area Option
        g.players[0].hand = vec!["EX8-052".into()];
        g.players[0].deck = vec!["T-P4".into()]; // §8-1-3 bonus draw
        g.players[1]
            .battle
            .push(inst(10, &["T-OU", "T-OU", "T-OU", "T-OT"])); // 3 dv cards
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[
                Answer::Number(2),      // ChoosePendingEffect: process both boxes in queue order
                Answer::Iids(vec![2]),  // §15-7-4: accept the Option-trash cost
                Answer::Iids(vec![2]),  // effect[1]: trash the battle-area Option (the cost)
                Answer::Iids(vec![10]), // ＜De-Digivolve 2＞ target
                // §16-12: declare the full peel — what the engine used to do on its own.
                Answer::Number(2),
            ],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the battle-area Option was trashed as the cost"
        );
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on the board");
        assert_eq!(
            target.stack().len(),
            2,
            "＜De-Digivolve 2＞ removed 2 digivolution cards (4 → 2)"
        );
    }

    // effect[1] REVERT-PROOF: no battle-area Option → the cost is unpayable → no-op.
    #[test]
    fn no_dedigivolve_without_battle_option() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &PLAIN4]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-P4"]));
        g.players[0].hand = vec!["EX8-052".into()];
        g.players[0].deck = vec!["T-P4".into()]; // §8-1-3 bonus draw
        g.players[1].battle.push(inst(10, &["T-OT"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            // Neither `[When Digivolving]` box is activatable here (see the sibling
            // `no_place_when_gate_fails` test note) → no decision at all.
            &[Answer::Number(2)],
        );
        let c = e.committed();
        let target = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on the board");
        assert_eq!(
            target.stack().len(),
            1,
            "no battle-area Option → the ＜De-Digivolve＞ box can't pay its cost → untouched"
        );
    }

    // inherited [When Attacking][OPT] via a real Attack: by trashing a battle-area Option, trash the
    // opponent's top security card. Attacks a suspended opponent Digimon (not the player) so the
    // ordinary §13 security check never engages — only THIS card's own effect touches security.
    #[test]
    fn inherited_trash_option_trashes_top_security() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &HOST6, &OPP_TOP]);
        let mut g = base_game();
        // Cyberdramon buried under a Lv.6 host (inherited-live) + a battle-area Option.
        g.players[0].battle.push(inst(1, &["EX8-052", "T-H6"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-DEV"]).with_effect_placement());
        let mut target = inst(10, &["T-OT"]);
        target.suspended = true; // §11-2-7-1: attackable only while suspended
        g.players[1].battle.push(target);
        g.players[1].security = vec!["T-OT".into(), "T-OT".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10),
            },
            &[Answer::Optional(Some(Box::new(Answer::Iids(vec![2]))))],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the battle-area Option was trashed as the cost"
        );
        assert_eq!(
            c.players[1].security.len(),
            1,
            "the opponent's top security card was trashed (2 → 1)"
        );
    }

    // §15-7-5: an empty opponent security stack does not hide the gate — the Option-trash cost is
    // payable, so the offer stands and accepting it really trashes the Option.
    #[test]
    fn the_inherited_gate_is_offered_without_opponent_security() {
        let reg = Registry::new(vec![&CARD, &DEVICE_OPT, &HOST6, &OPP_TOP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["EX8-052", "T-H6"]));
        g.players[0]
            .battle
            .push(inst(2, &["T-DEV"]).with_effect_placement());
        let mut target = inst(10, &["T-OT"]);
        target.suspended = true;
        g.players[1].battle.push(target);
        // p1 has no security.
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if matches!(d.kind, DecisionKind::Optional { .. })
                && d.prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref())
                    == Some(&SEC_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&SEC_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![2])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(saw_gate, "the gate is offered with no opponent security");
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the cost really was paid (the Option was trashed)"
        );
    }
}
