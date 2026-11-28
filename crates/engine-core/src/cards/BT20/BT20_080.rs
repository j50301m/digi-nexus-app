//! BT20-080 Fenriloogamon（フェンリルガモン） — Digimon / Purple·Red (DUAL) / Lv.6 / DP 12000 / play cost 12 / Mega /
//!   Virus / [Dark Animal]·[X Antibody]·[SoC]·[SEEKERS].
//! Digivolve: Red·Yellow Lv.5: Cost 4 (the digivolve-requirement colours are RED/YELLOW — a
//!   cross-colour DUAL distinct from the card's purple·red identity; §4-24 two single-colour OR lines,
//!   NEVER `colors:&[Red,Yellow]`).
//! [Special Digivolution Condition] [Digivolve] [Soloogarmon] or Lv.5 w/[SEEKERS] trait: Cost 3.
//! [Effect]
//!   ＜Scapegoat＞
//!   [When Digivolving] You may play 1 level 4 or lower [SoC] or [SEEKERS] trait Digimon card from your
//!     trash without paying the cost.
//!   [All Turns] When Tamer cards are placed in this Digimon's digivolution cards, activate 1 of this
//!     Digimon's [When Digivolving] effects. Then, 1 of your Digimon may attack a player.
//! [Inherited]
//!   [All Turns] [Once Per Turn] When any of your opponent's Digimon are deleted, if this Digimon has
//!     [Fenriloogamon] in its name, trash your opponent's top security card.
//! [Security] (none)
//! Q&A: Q4404 — after the [When Digivolving] re-activates, you MAY choose NOT to attack for the
//!   [All Turns] effect (the attack is optional).
//!
//! - DUAL: purple·red identity; the RED/YELLOW Lv.5 cost-4 digivolve line → two single-colour OR lines.
//!
//! - special digivolve line `[Soloogarmon] or Lv.5 w/[SEEKERS] trait: Cost 3` — a name-exact
//!   [Soloogarmon] line (colour/level-agnostic) PLUS a colourless Lv.5 `traits: ["シーカーズ"]` line, both
//!   cost 3.
//!
//! References: §16-32.

use crate::card_query::catalog::bt20_080 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt20_080::TRASH_PLAY_GATE;

use crate::decision::prompt::catalog::bt20_080::ATTACKER_PICK;

/// A ≤Lv.4 Digimon card with the [SoC] or [SEEKERS] trait — the trash-play candidate filter.
fn soc_or_seekers_le4(def: LiveCard<'_>) -> bool {
    def.printed_card_type() == CardType::Digimon
        && def.printed_level().matches(|l| l <= 4)
        && (crate::card_query::catalog::bt20_080::TRAIT_EXACT_1.matches(&def)
            || crate::card_query::catalog::bt20_080::TRAIT_EXACT_2.matches(&def))
}

/// `[When Digivolving]`: you may play 1 ≤Lv.4 [SoC]/[SEEKERS] Digimon from your trash for free.
fn when_digivolving(ctx: &ActivationCtx) -> RunResult {
    play_one_card_from_zones_gated(ctx, &[Zone::Trash], soc_or_seekers_le4, &TRASH_PLAY_GATE)
}

/// `[All Turns]` `When::WhenUnderPlaced`: when a TAMER is placed in THIS Digimon's digivolution cards,
/// re-activate 1 of this Digimon's [When Digivolving] effects, then 1 of your Digimon may attack a
/// player (Q4404 optional).
fn tamer_under_placed(ctx: &Ctx) -> RunResult {
    let Event::UnderPlaced { host, tamer, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon's digivolution cards" AND the placed card is a TAMER.
    if host != me || !tamer {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::then_sequence(
        vec![Op::ActivateEffectBox {
            target_iid: me,
            invocation: EffectInvocation {
                as_this_effect: None,

                all_boxes: false,
                under_card: None,
                optional: false,
            },
            when: When::WhenDigivolving,
            include_under: false,
            only_bottom: false,
            only_top_under: false,
        }],
        |ctx, _| {
            let mut ops = Vec::new();
            let attackers: Vec<_> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| ctx.can_effect_attack(iid, OptionalAttackScope::Player))
                .collect();
            if !attackers.is_empty()
                && let Some(attacker) = ctx
                    .pick_from_iids_prompt(attackers, 0, 1, &ATTACKER_PICK)?
                    .first()
                    .cloned()
            {
                ops.push(Op::OptionalDigimonAttack {
                    attacker,
                    scope: OptionalAttackScope::Player,
                    end_of_turn: false,
                });
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}

/// inherited `[All Turns][OPT]` `When::OnAnyDeletion`: an OPPONENT's Digimon was deleted (any cause) →
/// if THE CARRIER has [Fenriloogamon] in its name, trash the opponent's top security card.
fn inherited_opp_deletion_trash_sec(ctx: &Ctx) -> RunResult {
    if !ctx
        .event
        .deletions()
        .iter()
        .any(|m| m.owner != ctx.controller && m.facts.as_ref().is_some_and(|f| f.is_digimon))
    {
        return Ok(Outcome::Nothing);
    }

    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "if this Digimon has [Fenriloogamon] in its name" — the live instance name (honours an override).
    if !ctx.matches_name(&me, &query::NAME_CONTAINS_1) {
        return Ok(Outcome::Nothing);
    }
    let opp = 1 - ctx.controller;
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT20-080",
    name: "フェンリルガモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(12),
    digivolve: &[
        // DUAL digivolve requirement = two single-colour OR lines: RED/YELLOW Lv.5 cost 4.
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(5),
            cost: 4,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Soloogarmon]: Cost 3 (colour/level-agnostic, name-exact).
        DigivolveReq {
            cost: 3,
            name_exact: Some("ソルガルモン"),
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] Lv.5 w/[SEEKERS] trait: Cost 3.
        DigivolveReq {
            level: Some(5),
            cost: 3,
            traits: &["シーカーズ"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DARK_ANIMAL,
        crate::TypeTrait::X_ANTIBODY,
        crate::TypeTrait::SOC,
        crate::TypeTrait::SEEKERS,
    ],
    properties: &[Property::Scapegoat],
    effect_texts: &[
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
                "[When Digivolving] You may play 1 level 4 or lower [SoC] or [SEEKERS] trait Digimon card from your trash without paying the cost.",
                "【進化時】自分のトラッシュから、特徴に「SoC」/「シーカーズ」を持つLv.4以下のデジモンカード1枚をコストを支払わずに登場できる。",
                "【進化時】從我方廢卡區中，1張擁有「SoC」/「追尋者」特徵Lv.4以下的數碼寶貝卡不需耗費消耗值即可登場。",
                "【进化时】可以从我方的废弃区中，不支付费用登场1张拥有“SoC”/“SEEKERS”特征且等级不高于Lv.4的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When Tamer cards are placed in this Digimon's digivolution cards, activate 1 of this Digimon's [When Digivolving] effects. Then, 1 of your Digimon may attack a player.",
                "【お互いのターン】このデジモンの進化元にテイマーカードが置かれたとき、このデジモンの【進化時】効果1つを発揮する。その後、自分のデジモン1体でプレイヤーにアタックできる。",
                "【雙方回合】馴獸師卡放置在此數碼寶貝的進化元時，發揮此數碼寶貝1項【進化時】效果。之後，可以使用我方1隻數碼寶貝攻擊玩家。",
                "【双方的回合】当此数码宝贝的进化源中放置驯兽师卡牌时，发动此数码宝贝的1个【进化时】效果。此后，可以用我方的1只数码宝贝攻击玩家。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】[ターンに1回]",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When any of your opponent's Digimon are deleted, if this Digimon has [Fenriloogamon] in its name, trash your opponent's top security card.",
                "【お互いのターン】[ターンに1回]相手のデジモンが消滅したとき、このデジモンが名称に「フェンリルガモン」を含むなら、相手のセキュリティを上から1枚破棄する。",
                "【雙方回合】［每回合1次］對方的數碼寶貝消滅時，若此數碼寶貝名稱包含「芬里爾狼獸」，從對方安全區最上面廢除1張卡片。",
                "【双方的回合】[每回合1次]当对方的数码宝贝被消灭时，若此数码宝贝的名称中包含“芬里尔魔狼兽”，则丢弃对方安防区最上方的1张卡牌。",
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
            When::WhenUnderPlaced,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| tamer_under_placed(ctx),
            },
        ),
        Effect::new(
            When::OnAnyDeletion,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_opp_deletion_trash_sec(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED5: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    const SOC4: CardDef = CardDef {
        number: "T-SOC4",
        name: "Soc4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        traits: &[crate::TypeTrait::SOC],
        ..CardDef::EMPTY
    };
    static TAMER: CardDef = CardDef {
        number: "T-TAM",
        name: "Sometamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppD",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A driver whose [Main] effect places the Tamer at hand index 0 under Fenriloogamon (iid 1).
    static PLACER: CardDef = CardDef {
        number: "T-PLC",
        name: "Placermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlaceHandCardUnderAsDigivolution {
                            host: ctx.game.test_reference(1),
                            hand_index: 0,
                            bottom: true,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn dual_lines_scapegoat_and_xantibody() {
        assert!(
            CARD.digivolve.iter().all(|r| r.colors.len() <= 1),
            "DUAL = single-colour OR lines"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Red] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Yellow] && r.cost == 4)
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ソルガルモン") && r.cost == 3)
        );
        assert!(
            CARD.properties.contains(&Property::Scapegoat),
            "N2 ＜Scapegoat＞ printed icon"
        );
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体"),
            "[X Antibody] canonical trait is hyphenated"
        );
    }

    // [When Digivolving]: play a ≤Lv.4 [SoC] Digimon from the trash for free (gated yes → pick).
    #[test]
    fn when_digivolving_plays_soc_from_trash_free() {
        let reg = Registry::new(vec![&CARD, &RED5, &SOC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 7;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-R5"])); // a red Lv.5 source
        g.players[0].hand = vec!["BT20-080".into()];
        g.players[0].deck = vec!["T-R5".into()]; // §8-1-3 draw
        g.players[0].trash = vec!["T-SOC4".into()]; // the free-play candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-SOC4")),
            "the ≤Lv.4 [SoC] was played from the trash"
        );
    }

    // [All Turns]: placing a TAMER in this Digimon's dvc re-activates the [When Digivolving] (offers the
    // trash-play again), then offers the optional player-attack — decline both to keep the test simple.
    #[test]
    fn tamer_under_placed_reactivates_when_digivolving() {
        let reg = Registry::new(vec![&CARD, &TAMER, &OPP_D, &PLACER, &SOC4]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT20-080"])); // Fenriloogamon (the host)
        g.players[0].battle.push(inst(2, &["T-PLC"])); // the driver
        g.players[0].hand = vec!["T-TAM".into()];
        g.players[0].trash = vec!["T-SOC4".into()]; // a candidate for the re-activated [When Digivolving]
        g.players[1].battle.push(inst(10, &["T-OPPD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        let mut reactivated = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&TRASH_PLAY_GATE)
            {
                reactivated = true;
            }
            if e.decision()
                .is_some_and(|d| matches!(d.kind, DecisionKind::Optional { .. }))
                && (true)
            {
                r = e.resume(Answer::Optional(None));
                continue;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline every optional gate
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            reactivated,
            "placing a Tamer re-activated the [When Digivolving] (its gate was offered)"
        );
    }

    #[test]
    fn invoked_play_finishes_before_fresh_rush_player_attack_or_refusal() {
        static RUSH: CardDef = CardDef {
            properties: &[Property::Rush],
            ..SOC4
        };
        let reg = Registry::new(vec![&CARD, &TAMER, &OPP_D, &PLACER, &RUSH]);
        for accept_attack in [false, true] {
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 5;
            g.next_iid = 40;
            g.players[0]
                .battle
                .push(inst(1, &["BT20-080"]).with_suspended(true));
            g.players[0]
                .battle
                .push(inst(2, &["T-PLC"]).with_suspended(true));
            g.players[0].hand = vec!["T-TAM".into()];
            g.players[0].trash = vec!["T-SOC4".into()];
            g.players[1]
                .battle
                .push(inst(10, &["T-OPPD"]).with_suspended(true));
            g.players[1].security = vec!["T-TAM".into(); 2];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::ActivateMain { iid: 2 });
            let mut attack_gates = 0;
            for _ in 0..30 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                let d = e.decision().expect("decision").clone();
                r = match d.kind.selection_kind().clone() {
                    DecisionKind::YesNo | DecisionKind::Confirm
                        if d.prompt
                            .processing_label
                            .as_ref()
                            .or(d.prompt.label.as_ref())
                            == Some(&TRASH_PLAY_GATE) =>
                    {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { .. }
                        if d.prompt.label.as_ref() == Some(&ATTACKER_PICK) =>
                    {
                        attack_gates += 1;
                        assert!(e.game().players[0].trash.is_empty());
                        assert!(
                            e.game().players[0].battle.iter().any(|i| i.iid == 40
                                && i.stack_top().map(String::as_str) == Some("T-SOC4"))
                        );
                        assert_eq!(e.game().players[1].security.len(), 2);
                        e.answer_choice(Answer::Iids(if accept_attack { vec![40] } else { vec![] }))
                    }
                    DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                    DecisionKind::ChooseDigimon { options, .. }
                        if d.prompt.label.as_ref() == Some(&ATTACKER_PICK) =>
                    {
                        assert_eq!(options, vec![40]);
                        e.answer_choice(Answer::Iids(vec![40]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                    other => panic!("unexpected decision: {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(attack_gates, 1);
            assert_eq!(
                e.committed().players[1].security.len(),
                if accept_attack { 1 } else { 2 }
            );
            assert!(e.committed().players[1].battle.iter().any(|i| i.iid == 10));
            assert_eq!(
                e.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 40)
                    .expect("played attacker")
                    .suspended,
                accept_attack
            );
        }
    }

    // Inherited [All Turns][OPT] `When::OnAnyDeletion`: an OPPONENT's Digimon is deleted and the carrier
    // is named [Fenriloogamon] → trash the opponent's top security card.
    #[test]
    fn inherited_trashes_opp_security_on_opp_deletion() {
        // A p0 [Main] Digimon that deletes the opponent's iid 10 (the deletion the inherited reacts to).
        static DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Deletermon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(4),
            dp: CardNumber::new(5000),
            play_cost: CardNumber::new(0),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(10),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DELETER, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 5;
        g.next_iid = 40;
        // p0 carrier: a [Fenriloogamon]-named top is BT20-080 itself (its own name matches) — bury the
        // inherited box live under a higher card whose name still contains "Fenriloogamon".
        g.players[0].battle.push(inst(1, &["BT20-080", "BT20-080"])); // top name = Fenriloogamon
        g.players[0].battle.push(inst(2, &["T-DEL"])); // the deleter
        g.players[1].battle.push(inst(10, &["T-OPPD"])); // the opponent Digimon to delete
        g.players[1].security = vec!["T-OPPD".into(), "T-OPPD".into()];
        let sec_before = g.players[1].security.len();
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Iids(vec![]));
        }
        let c = e.committed();
        assert_eq!(
            c.players[1].security.len(),
            sec_before - 1,
            "the opponent's top security was trashed on the opponent-Digimon deletion"
        );
    }
}
