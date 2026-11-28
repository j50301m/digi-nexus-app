//! BT15-081 Leviamon (X Antibody)（リヴァイアモンX抗体） — Digimon / Purple / Lv.6 / DP 14000 / play 14 / digivolve Purple 6
//!   from Lv.5 / Mega / Virus / [Demon Lord]/[Seven Great Demon Lords]/[X Antibody].
//! Effect: [Special Digivolution Condition] [Digivolve] [Leviamon]: Cost 2
//!         [Trash] [All Turns] When an effect plays an opponent's Digimon or Tamer, 1 of your
//!           [Leviamon] or Digimon with [X Antibody] in their digivolution cards may digivolve into
//!           this card without paying the cost.
//!         ＜Security Attack +2＞
//!         [When Digivolving] If your opponent has as many or more total Digimon and Tamers as you,
//!           delete 1 of their Tamers. Then, delete 1 of your opponent's level 3, 1 of their level 5
//!           and 1 of their level 7 Digimon.
//! Inherited: (none)
//! Security: (none)
//! Q&A: Q2575 — the {Trash} effect does NOT trigger when an effect plays a Digimon into the opponent's
//!   BREEDING area. Q2576 — it DOES trigger when one of YOUR effects plays an opponent's Digimon.
//!   Q2578 — it triggers when a Digimon/Tamer is played by a [Security] effect during your [Leviamon]'s
//!   security check (so the attacking [Leviamon] can digivolve mid-check). Q4707 — the [When Digivolving]
//!   "then" delete-Lv3/5/7 runs EVEN IF the "if your opponent has as many or more …" condition fails
//!   (the `if` only gates the delete-1-Tamer step).

use crate::card_query::catalog::bt15_081 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_081::DELETE_LV3;
use crate::decision::prompt::catalog::bt15_081::DELETE_LV5;
use crate::decision::prompt::catalog::bt15_081::DELETE_LV7;
use crate::decision::prompt::catalog::bt15_081::DELETE_TAMER;
use crate::decision::prompt::catalog::bt15_081::DIGIVOLVE_GATE;
use crate::decision::prompt::catalog::bt15_081::DIGIVOLVE_SOURCE;

/// "1 of your [Leviamon] OR Digimon with [X Antibody] in their digivolution cards" — for each of the
/// controller's battle Digimon, true when its TOP is named [Leviamon] (alias-aware) OR any card in its
/// DIGIVOLUTION cards (below the top) is NAMED "X Antibody" (`name_is` = printed name ∪ `also_named`,
/// so EX5-070's "(Rule) Name: Also treated as [X Antibody]" counts).
fn leviamon_or_xab_stack_sources(ctx: &Ctx) -> Vec<Iid> {
    let me = ctx.controller;
    ctx.game
        .battle(me)
        .filter(|inst| {
            // Must be a field Digimon (not a Tamer) to be a digivolve source.
            let is_digimon_top =
                top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| d.is_digimon());
            if !is_digimon_top {
                return false;
            }
            // "[Leviamon]" — live name read (M1 : board name reads use the instance reader,
            // so a name override is honoured).
            let top_is_leviamon = ctx.matches_name(&inst.iid(), &query::NAME_EXACT_LEVIAMON);
            // "[X Antibody] in their digivolution cards" — a card NAMED "X Antibody" among the
            // UNDER-cards (strictly below the active top), NOT the trait.
            let xab_under = inst
                .under_cards(ctx.registry)
                .any(|(_, d)| query::NAME_EXACT_X_ANTIBODY.matches(&d));
            top_is_leviamon || xab_under
        })
        .map(|inst| inst.iid())
        .collect()
}

/// effect[0] `{Trash}[All Turns]` reactor: an effect played an OPPONENT's Digimon/Tamer → a board
/// [Leviamon]/[X-Antibody] Digimon may digivolve into THIS trash copy free.
fn trash_digivolve_reactor_trigger(ctx: &Ctx) -> bool {
    ctx.event
        .plays()
        .iter()
        .any(|play| play.by_effect && play.player != ctx.controller)
}

fn trash_digivolve_reactor(ctx: &ActivationCtx) -> RunResult {
    // Confirm THIS copy is still in the controller's trash (Q-style: it acts from the trash).
    let Some(trash_index) = ctx.source_trash_index() else {
        return Ok(Outcome::Nothing);
    };
    // Q1740: the requirements are read, so a source in the effect's own pool still has to be one
    // the engine says may reach this trash slot.
    let sources: Vec<Iid> = leviamon_or_xab_stack_sources(ctx)
        .into_iter()
        .filter(|s| {
            ctx.effect_digivolve_candidates(
                s,
                CardZone::Trash,
                &crate::effect_evolution::catalog::bt15_081::RESPECT.mode(),
                LineScope::PrintedRequirements,
                None,
                &|_| true,
            )
            .contains(&trash_index)
        })
        .collect();
    // "may" — a labeled yes/no gate, offered only when a legal source exists.
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&DIGIVOLVE_GATE, |ctx| {
        let Some(target) = ctx
            .pick_from_iids_prompt(sources, 1, 1, &DIGIVOLVE_SOURCE)?
            .first()
            .cloned()
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::EffectDigivolveFromTrash {
            controller: ctx.controller,
            target,
            trash_index,
            payment: Payment::WithoutPaying,
            // Q1740: "without paying the cost" waives the price, not the requirements.
            requirements: crate::effect_evolution::catalog::bt15_081::RESPECT.mode(),
            lines: LineScope::PrintedRequirements,
            line_cost_cap: None,
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

/// "the opponent's TOTAL field Digimon and Tamers" / "yours" — count battle-area instances on each side
/// (Digimon incl. field DigiEgg + Tamers). A pure board read.
fn total_digimon_and_tamers(ctx: &Ctx, player: Pid) -> usize {
    ctx.game
        .battle(player)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_digimon() || d.is_tamer())
        })
        .count()
}

/// Delete 1 opponent Digimon at EXACTLY level `lvl` (forced pick among the ties; none → no-op). Appends
/// to `ops`.
fn delete_one_at_level(
    ctx: &Ctx,
    ops: &mut Vec<Op>,
    lvl: u8,
    prompt: &PromptRef,
) -> Result<(), NeedDecision> {
    if let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().min_level(lvl).max_level(lvl),
        false,
        prompt,
    )? {
        ops.push(Op::Delete { iid: target });
    }
    Ok(())
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let me = ctx.controller;
    let opp = 1 - me;
    // "If your opponent has as many or more total Digimon and Tamers as you, delete 1 of their Tamers."
    // Q4707: the `if` gates ONLY this delete-1-Tamer step. A Tamer is not a Digimon, so the candidate
    // pool is the opponent-side Tamer filter (BT13-031 idiom) over `pick_from_iids`.
    if total_digimon_and_tamers(ctx, opp) >= total_digimon_and_tamers(ctx, me) {
        let opp_tamers =
            ctx.all_digimons(Filter::opponent_digimon().card_type(Some(CardType::Tamer)));
        if !opp_tamers.is_empty()
            && let Some(tamer) = ctx
                .pick_from_iids_prompt(opp_tamers, 1, 1, &DELETE_TAMER)?
                .first()
                .cloned()
        {
            return Ok(Outcome::then_sequence(
                vec![Op::Delete { iid: tamer }],
                |ctx, _| delete_levels(ctx),
            ));
        }
    }
    delete_levels(ctx)
}

fn delete_levels(ctx: &Ctx) -> RunResult {
    let mut ops = Vec::new();
    // "Then, delete 1 of your opponent's level 3, 1 of their level 5 and 1 of their level 7 Digimon."
    // Q4707: runs regardless of the `if` above. Each is an independent forced pick among that level.
    delete_one_at_level(ctx, &mut ops, 3, &DELETE_LV3)?;
    delete_one_at_level(ctx, &mut ops, 5, &DELETE_LV5)?;
    delete_one_at_level(ctx, &mut ops, 7, &DELETE_LV7)?;
    Ok(if ops.is_empty() {
        Outcome::Nothing
    } else {
        Outcome::Sequence(ops)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT15-081",
    name: "リヴァイアモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(14000),
    play_cost: CardNumber::new(14),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Purple],
            level: Some(5),
            cost: 6,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Leviamon]: Cost 2 (colour-agnostic, name-exact).
        DigivolveReq {
            cost: 2,
            name_exact: Some("リヴァイアモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[
        crate::TypeTrait::DEMON_LORD,
        crate::TypeTrait::SEVEN_GREAT_DEMON_LORDS,
        crate::TypeTrait::X_ANTIBODY,
    ],
    properties: &[Property::SecurityAttack(2)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] If your opponent has as many or more total Digimon and Tamers as you, delete 1 of their Tamers. Then, delete 1 of your opponent's level 3, 1 of their level 5 and 1 of their level 7 Digimon.",
                "【進化時】相手のデジモンとテイマーの合計体数が自分のデジモンとテイマーの合計体数以上なら、相手のテイマー1体を消滅させる。その後、Lv.3とLv.5とLv.7の相手のデジモン1体ずつを消滅させる。",
                "【進化時】若對方場上數碼寶貝和馴獸師合計的數量多於等於我方場上數碼寶貝和馴獸師合計的數量，消滅對方1隻馴獸師。之後，消滅對方Lv.3和Lv.5和Lv.7的數碼寶貝各1隻。",
                "【进化时】若对方数码宝贝和驯兽师的合计数量与我方数码宝贝和驯兽师的合计数量相同或更多，则消灭对方的1张驯兽师。此后，消灭对方1只Lv.3的数码宝贝、1只Lv.5的数码宝贝和1只Lv.7的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-registration-0",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Trash] [All Turns]",
                "［トラッシュ］【お互いのターン】",
                "［廢卡區］【雙方回合】",
                "[废弃区]【双方的回合】",
            )),
            text: PromptText::new(
                "[Trash] [All Turns] When an effect plays an opponent's Digimon or Tamer, 1 of your [Leviamon] or Digimon with [X Antibody] in their digivolution cards may digivolve into this card without paying the cost.",
                "［トラッシュ］【お互いのターン】効果で相手のデジモン/テイマーが登場したとき、自分の「リヴァイアモン」か進化元に「X抗体」がある自分のデジモン1体をこのカードにコストを支払わずに進化できる。",
                "［廢卡區］【雙方回合】對方的數碼寶貝/馴獸師因效果登場時，我方的「利維坦獸」或我方1隻進化元中有「X抗體」的數碼寶貝不需耗費消耗值即可進化成這張卡片。",
                "[废弃区]【双方的回合】当对方的数码宝贝/驯兽师因效果而登场时，可以不支付费用将我方的“利维亚兽”或我方1只进化源中存在“X抗体”的数码宝贝进化成此卡牌。",
            ),
        },
    ],
    effects: &[
        // {Trash}[All Turns] — Digimon-play half (A4 broadcast).
        Effect::new(
            When::WhenPlayedByEffect,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(trash_digivolve_reactor_trigger)),
                run: |ctx| trash_digivolve_reactor(ctx),
            },
        ),
        // {Trash}[All Turns] — Tamer-play half (M9 broadcast).
        Effect::new(
            When::WhenTamerPlayed,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Trash,
                uses_per_turn: 0,
                condition: Some(EffectCondition::AtTrigger(trash_digivolve_reactor_trigger)),
                run: |ctx| trash_digivolve_reactor(ctx),
            },
        ),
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
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static LEVIAMON: CardDef = CardDef {
        number: "T-LEV",
        name: "リヴァイアモン",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(13000),
        play_cost: CardNumber::new(13),
        ..CardDef::EMPTY
    };
    /// The card NAMED "X Antibody" (BT9-109's shape) — deliberately carries NO [X-Antibody] trait,
    /// so only the NAME can satisfy "[X Antibody] in their digivolution cards".
    static XAB_NAMED: CardDef = CardDef {
        number: "T-XAN",
        name: "X抗体",
        card_type: CardType::Option,
        colors: &[Color::White],
        play_cost: CardNumber::new(0),
        ..CardDef::EMPTY
    };
    /// Its mirror: the [X-Antibody] TRAIT under a different name, so only the trait could match.
    static XAB_UNDER: CardDef = CardDef {
        number: "T-XAB",
        name: "Xabmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static PURPLE5: CardDef = CardDef {
        number: "T-P5",
        name: "Purple5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_TAMER: CardDef = CardDef {
        number: "T-OT",
        name: "OppTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L3: CardDef = CardDef {
        number: "T-L3",
        name: "OppL3",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP_L5: CardDef = CardDef {
        number: "T-L5",
        name: "OppL5",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static OPP_L7: CardDef = CardDef {
        number: "T-L7",
        name: "OppL7",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(15000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };
    // An OWN-side Digimon whose [On Play] effect-plays an OPPONENT's Digimon (to fire the {Trash} react).
    static EFFECT_PLAYER: CardDef = CardDef {
        number: "T-EFP",
        name: "Effplaymon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(0),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let opp = 1 - ctx.controller;
                    if ctx.game.deck_len(opp) == 0 {
                        return Ok(crate::OutcomeData::Nothing);
                    }
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::PlayCardFromZone {
                            player: opp,
                            zone: Zone::DeckTop,
                            index: ctx.game.deck_len(opp).saturating_sub(1),
                            payment: Payment::WithoutPaying,
                            trigger_on_play: false,
                            then_grant: None,
                            enters_suspended: false,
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
    fn digivolve_lines_and_security_attack() {
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "printed Lv.5 line + [Leviamon] special line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("リヴァイアモン") && r.cost == 2),
            "the [Leviamon] special line is cost 2"
        );
        assert!(CARD.properties.contains(&Property::SecurityAttack(2)));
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

    // {Trash}[All Turns]: a YOUR effect plays the OPPONENT's Digimon (Q2576) → a board [Leviamon]
    // digivolves into Leviamon (X Antibody) from the trash for free; the [When Digivolving] then runs.
    #[test]
    fn trash_reactor_digivolves_board_leviamon_into_self() {
        let reg = Registry::new(vec![&CARD, &LEVIAMON, &EFFECT_PLAYER, &OPP_L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 50;
        // p0 has a board [Leviamon] (digivolve source) + Leviamon (X Antibody) in the trash.
        g.players[0].battle.push(inst(1, &["T-LEV"]));
        g.players[0].hand = vec!["T-EFP".into()]; // p0 plays Effplaymon → effect-plays p1's deck top
        g.players[0].deck = vec!["T-LEV".into(); 3]; // §8-1-3 digivolve draw source
        g.players[0].trash = vec!["BT15-081".into()]; // the {Trash} reactor (the digivolve-into card)
        g.players[1].deck = vec!["T-L3".into()]; // the effect-played opponent Digimon (Lv.3)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the trash digivolve
                // The source pick offers only the board [Leviamon] (iid 1); the later [When Digivolving]
                // delete picks offer opponent targets — answer each with whatever it actually offers.
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let lev = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            lev.stack_top().map(String::as_str),
            Some("BT15-081"),
            "the board [Leviamon] digivolved into Leviamon (X Antibody) from the trash"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT15-081"),
            "left the trash"
        );
    }

    // The source pool's second half — "Digimon with [X Antibody] in their digivolution cards" — is a
    // §2-3-1-2 NAME reference: an under-card NAMED "X Antibody" makes a NON-[Leviamon] Digimon an
    // eligible source, while an [X-Antibody]-TRAIT under-card does not (with no [Leviamon] on board,
    // an empty pool means the reactor never even offers its gate).
    #[test]
    fn xab_stack_source_is_a_name_reference_not_the_trait() {
        for (under, eligible) in [("T-XAN", true), ("T-XAB", false)] {
            let reg = Registry::new(vec![
                &CARD,
                &PURPLE5,
                &XAB_NAMED,
                &XAB_UNDER,
                &EFFECT_PLAYER,
                &OPP_L3,
            ]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 8;
            g.memory = 8;
            g.next_iid = 50;
            // p0's only Digimon is a NON-[Leviamon] Lv.5 over the under-card under test.
            g.players[0].battle.push(inst(1, &[under, "T-P5"]));
            g.players[0].hand = vec!["T-EFP".into()];
            g.players[0].deck = vec!["T-P5".into(); 3];
            g.players[0].trash = vec!["BT15-081".into()];
            g.players[1].deck = vec!["T-L3".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 40 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                if !eligible {
                    assert!(
                        !matches!(kind, DecisionKind::YesNo),
                        "{under}: an empty source pool never offers the reactor's gate"
                    );
                }
                r = match kind {
                    DecisionKind::YesNo | DecisionKind::Confirm => {
                        e.answer_choice(Answer::Bool(true))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => e.answer_choice(Answer::Iids(
                        options.first().copied().into_iter().collect(),
                    )),
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Iids(vec![])),
                };
            }
            let c = e.committed();
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .and_then(|i| i.stack_top())
                    .map(String::as_str)
                    == Some("BT15-081"),
                eligible,
                "{under}: digivolved-into-this-card == eligible-as-source"
            );
            assert_eq!(
                !c.players[0].trash.iter().any(|x| x == "BT15-081"),
                eligible,
                "{under}: the trash copy only leaves the trash when a source was eligible"
            );
        }
    }

    /// A purple Lv.6 that is not named [Leviamon]: in the effect's own pool via an "X Antibody"
    /// under-card, but meeting neither the Lv.5 line nor the [Leviamon] one.
    static PURPLE6: CardDef = CardDef {
        number: "T-P6",
        name: "Purple6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    // Q1740: "without paying the cost" is not "ignoring the digivolution requirements". A source
    // the effect's own pool accepts still has to meet a printed line — with none that does, there
    // is nothing to ask about.
    #[test]
    fn no_source_the_printed_line_accepts_asks_nothing() {
        let reg = Registry::new(vec![&CARD, &PURPLE6, &XAB_NAMED, &EFFECT_PLAYER, &OPP_L3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-XAN", "T-P6"]));
        g.players[0].hand = vec!["T-EFP".into()];
        g.players[0].deck = vec!["T-P6".into(); 3];
        g.players[0].trash = vec!["BT15-081".into()];
        g.players[1].deck = vec!["T-L3".into()];
        let mut e = Engine::new(g, &reg);
        let mut saw_gate = false;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DIGIVOLVE_GATE) {
                saw_gate = true;
            }
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(!saw_gate, "no source the line accepts → no gate");
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(2),
            "no printed line accepts the source, so nothing was stacked onto it"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "BT15-081"),
            "the trash copy stayed in the trash"
        );
        assert_eq!(c.memory, 8, "nothing was paid");
    }

    // With BOTH a Lv.5 the purple line accepts and a Lv.6 it refuses in the effect's own pool, only
    // the Lv.5 is offered as the source.
    #[test]
    fn the_source_pick_offers_only_the_digimon_the_line_accepts() {
        let reg = Registry::new(vec![
            &CARD,
            &PURPLE6,
            &XAB_UNDER,
            &XAB_NAMED,
            &EFFECT_PLAYER,
            &OPP_L3,
        ]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-XAN", "T-P6"])); // Lv.6 — no line accepts it
        g.players[0].battle.push(inst(2, &["T-XAN", "T-XAB"])); // Lv.5 purple — the cost-6 line does
        g.players[0].hand = vec!["T-EFP".into()];
        g.players[0].deck = vec!["T-P6".into(); 3];
        g.players[0].trash = vec!["BT15-081".into()];
        g.players[1].deck = vec!["T-L3".into()];
        let mut e = Engine::new(g, &reg);
        let mut source_options: Option<Vec<crate::Iid>> = None;
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            let is_source_pick = d.prompt.label.as_ref() == Some(&DIGIVOLVE_SOURCE);
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    if is_source_pick {
                        source_options = Some(options.clone());
                    }
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            source_options,
            Some(vec![2]),
            "only the Lv.5 meets a printed line"
        );
        assert_eq!(
            e.committed().players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT15-081"),
        );
    }

    // {Trash}[All Turns] Tamer-play half: a YOUR effect plays the OPPONENT's TAMER → the same react
    // fires (effect[1] `When::WhenTamerPlayed`, distinct effect slot from the Digimon-play half).
    #[test]
    fn trash_reactor_digivolves_on_opponent_tamer_played() {
        let reg = Registry::new(vec![&CARD, &LEVIAMON, &EFFECT_PLAYER, &OPP_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 50;
        // p0 has a board [Leviamon] (digivolve source) + Leviamon (X Antibody) in the trash.
        g.players[0].battle.push(inst(1, &["T-LEV"]));
        g.players[0].hand = vec!["T-EFP".into()]; // p0 plays Effplaymon → effect-plays p1's deck top
        g.players[0].deck = vec!["T-LEV".into(); 3]; // §8-1-3 digivolve draw source
        g.players[0].trash = vec!["BT15-081".into()]; // the {Trash} reactor (the digivolve-into card)
        g.players[1].deck = vec!["T-OT".into()]; // the effect-played opponent TAMER
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the trash digivolve
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(options.first().copied().into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-OT")),
            "the opponent's Tamer was played by the effect"
        );
        let lev = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("source on field");
        assert_eq!(
            lev.stack_top().map(String::as_str),
            Some("BT15-081"),
            "the board [Leviamon] digivolved into Leviamon (X Antibody) from the trash \
             (WhenTamerPlayed react)"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT15-081"),
            "left the trash"
        );
    }

    // [When Digivolving] Q4707: opponent total < yours → the delete-1-Tamer is SKIPPED, but the
    // delete-Lv3/5/7 STILL runs.
    #[test]
    fn when_digivolving_then_runs_even_if_condition_fails() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &OPP_TAMER, &OPP_L3, &OPP_L5, &OPP_L7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 50;
        // YOU have 2 (source + a spare); opponent has only the Tamer + 3 Digimon = 4? Make yours larger:
        // give p0 several Digimon so opp total < yours → the if-condition fails.
        g.players[0].battle.push(inst(1, &["T-P5"])); // digivolve source (iid 1)
        g.players[0].battle.push(inst(2, &["T-P5"]));
        g.players[0].battle.push(inst(3, &["T-P5"]));
        g.players[0].battle.push(inst(4, &["T-P5"]));
        g.players[0].battle.push(inst(5, &["T-P5"])); // p0 total = 5
        g.players[0].hand = vec!["BT15-081".into()]; // digivolve from hand onto the Lv.5 source
        g.players[0].deck = vec!["T-P5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OT"])); // opp Tamer
        g.players[1].battle.push(inst(11, &["T-L3"])); // Lv.3
        g.players[1].battle.push(inst(12, &["T-L5"])); // Lv.5
        g.players[1].battle.push(inst(13, &["T-L7"])); // Lv.7 — opp total = 4 < 5
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut tamer_pick_offered = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DELETE_TAMER) {
                tamer_pick_offered = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            !tamer_pick_offered,
            "the delete-1-Tamer is skipped (opp total < yours, Q4707)"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the opponent Tamer survives"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.3 deleted (Q4707 'then' runs)"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "Lv.5 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 13),
            "Lv.7 deleted"
        );
    }

    // [When Digivolving]: opponent total ≥ yours → delete 1 Tamer AND the Lv3/5/7 Digimon.
    #[test]
    fn when_digivolving_deletes_tamer_and_levels() {
        let reg = Registry::new(vec![&CARD, &PURPLE5, &OPP_TAMER, &OPP_L3, &OPP_L5, &OPP_L7]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 8;
        g.memory = 8;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-P5"])); // the digivolve source — p0 total = 1
        g.players[0].hand = vec!["BT15-081".into()];
        g.players[0].deck = vec!["T-P5".into(); 3];
        g.players[1].battle.push(inst(10, &["T-OT"])); // Tamer
        g.players[1].battle.push(inst(11, &["T-L3"]));
        g.players[1].battle.push(inst(12, &["T-L5"]));
        g.players[1].battle.push(inst(13, &["T-L7"])); // opp total = 4 ≥ 1
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        let mut tamer_pick_offered = false;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt.label.as_ref() == Some(&DELETE_TAMER) {
                tamer_pick_offered = true;
            }
            if d.prompt.label.as_ref() == Some(&DELETE_LV3) {
                assert!(
                    !e.game().players[1].battle.iter().any(|i| i.iid == 10),
                    "the Tamer is deleted before the next stage asks for Digimon"
                );
                assert!(e.game().players[1].battle.iter().any(|i| i.iid == 11));
                assert!(e.game().players[1].battle.iter().any(|i| i.iid == 12));
                assert!(e.game().players[1].battle.iter().any(|i| i.iid == 13));
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } => {
                    let pick = options.first().copied().unwrap_or(0);
                    e.answer_choice(Answer::Iids(vec![pick]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert!(
            tamer_pick_offered,
            "delete-1-Tamer offered (opp total ≥ yours)"
        );
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Tamer was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.3 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "Lv.5 deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 13),
            "Lv.7 deleted"
        );
    }
    #[test]
    fn trash_reactor_ignores_opponents_normal_tamer_play() {
        let reg = Registry::new(vec![&CARD, &LEVIAMON, &OPP_TAMER]);
        let mut game = Game::new();
        game.turn = 1;
        game.phase = Phase::Main;
        game.turn_count = 8;
        game.memory = -8;
        game.next_iid = 50;
        game.players[0].battle.push(inst(1, &[LEVIAMON.number]));
        game.players[0].trash = vec![CARD.number.into()];
        game.players[1].hand = vec![OPP_TAMER.number.into()];
        let mut engine = Engine::new(game, &reg);
        assert_eq!(
            engine.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::Idle
        );
        assert_eq!(engine.committed().players[0].trash.len(), 1);
        assert_eq!(
            engine.committed().players[0].battle[0]
                .stack_top()
                .map(String::as_str),
            Some(LEVIAMON.number)
        );
    }
}
