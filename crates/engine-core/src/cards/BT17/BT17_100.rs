//! BT17-100 Doomsday Clock（終末のトケイ） — Black Option / play cost 3.
//! Effect: [Security] Add this card to the hand.
//!         [Main] Play 1 [Diaboromon] Token without paying the cost. Then, place this card as the
//!           bottom digivolution card of 1 your Digimon with [Diaboromon] in its name and without
//!           [Doomsday Clock] in its digivolution cards. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/
//!           Unidentified/3000 DP)
//!         [Start of Your Turn] If your battle area has 4 placed [Doomsday Clock]s, you win the game.
//! Inherited: [All Turns] When this Digimon would leave the battle area by an opponent's effect, by
//!              deleting 1 of your other [Diaboromon], prevent it from leaving.
//!            [End of Opponent's Turn] Place 1 [Doomsday Clock] from this Digimon's digivolution cards
//!              in the battle area.
//! Security: (none)
//!
//! References: Q2896, Q2897, Q2898, Q2899, §16-17, §7-1, §9-1-5.

use crate::card_query::catalog::bt17_100 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_100::LEAVE_GATE;
use crate::decision::prompt::catalog::bt17_100::LEAVE_PICK;
use crate::decision::prompt::catalog::bt17_100::MAIN_HOST;
use crate::decision::prompt::catalog::bt17_100::PLACE_CLOCK;

/// §2-3-1-3 "a Digimon with [Diaboromon] in its name" (field instance, override-aware name).
fn diaboromon_in_name(ctx: &Ctx, iid: Iid) -> bool {
    ctx.matches_name(&iid, &query::PRINTED_1)
        && top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.is_digimon())
}

/// §2-3-1-2 "1 of your other [Diaboromon]" — the card named exactly [Diaboromon].
fn is_diaboromon(ctx: &Ctx, iid: Iid) -> bool {
    ctx.matches_name(&iid, &query::PRINTED_2)
        && top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| d.is_digimon())
}

/// Whether `iid`'s digivolution cards contain a [Doomsday Clock] (strictly below the top).
fn has_doomsday_clock_under(ctx: &Ctx, iid: Iid) -> bool {
    let Some(inst) = ctx.game.instance(&iid) else {
        return false;
    };
    inst.under_cards(ctx.registry)
        .map(|(_, d)| d)
        .any(|d| query::PRINTED_3.matches(&d))
}

fn main_use(ctx: &Ctx) -> RunResult {
    Ok(Outcome::then_sequence(
        vec![Op::CreateToken {
            player: ctx.controller,
            token: "BT2-Diaboromon-Token".into(),
            count: 1,
        }],
        |ctx, _| {
            // "place this card as the bottom digivolution card of 1 your [Diaboromon] WITHOUT [Doomsday Clock]
            // in its digivolution cards" — exclude tokens (Q2896: cards can't be placed under a token).
            let hosts: Vec<Iid> = ctx
                .all_digimons(Filter::your_digimon())
                .into_iter()
                .filter(|iid| {
                    diaboromon_in_name(ctx, iid.clone())
                        && !has_doomsday_clock_under(ctx, iid.clone())
                        && top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| !d.is_token())
                })
                .collect();
            let mut ops = Vec::new();
            // "Then, place this card as the bottom digivolution card of …" — only if a legal host exists.
            // (Q2896: the just-played token is excluded, so it is never a candidate.)
            if !hosts.is_empty()
                && let Some(host) = ctx
                    .pick_from_iids_prompt(hosts, 1, 1, &MAIN_HOST)?
                    .into_iter()
                    .next()
            {
                ops.push(Op::PlaceThisOptionUnderDigimon { host });
            }
            Ok(Outcome::Sequence(ops))
        },
    ))
}

fn start_of_turn(ctx: &Ctx) -> RunResult {
    // "[Start of Your Turn]" — only on the controller's turn.
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing);
    }
    // "If your battle area has 4 placed [Doomsday Clock]s" — count Option instances named [Doomsday
    // Clock] (their TOP card is the Option) in the controller's battle area.
    let placed = ctx
        .game
        .battle(ctx.controller)
        .filter(|inst| {
            top_card_def(ctx.game, ctx.registry, inst.iid()).is_some_and(|d| {
                ctx.game.is_battle_option(ctx.registry, &inst.iid())
                    && d.matches_option_name(&query::PRINTED_3)
            })
        })
        .count();
    if placed < 4 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::WinGame {
        player: ctx.controller,
    }]))
}

/// Inherited `[All Turns]` self-prevent (`When::WouldLeave`, BT14-056 idiom): when the carrier would
/// leave by an OPPONENT's effect, pay "by deleting 1 of your other [Diaboromon]" → prevent.
static INHERITED_PREVENT_LEAVE_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        let Event::WouldLeave { iid, by_player, .. } = ctx.event.clone() else {
            return false;
        };
        let Some(host) = ctx.self_iid.clone() else {
            return false;
        };
        // "this Digimon would leave" — a SELF-replacement only (the M7 board sweep also delivers
        // `WouldLeave` to other instances; another card's leave must not prompt/burn this).
        if iid != host {
            return false;
        }
        // "by an opponent's effect" — the leave cause must be the OPPONENT's effect.
        if by_player != Some(1 - ctx.controller) {
            return false;
        }
        // "1 of your OTHER [Diaboromon]" (excluding the leaving carrier).
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&LEAVE_GATE),
        payment: CostPlan::One(CostPart::DeleteField {
            may_decline: false,
            candidates: |ctx| {
                let Some(host) = ctx.self_iid.clone() else {
                    return vec![];
                };
                ctx.all_digimons(Filter::your_digimon().exclude(Some(host)))
                    .into_iter()
                    .filter(|d| is_diaboromon(ctx, d.clone()))
                    .collect()
            },
            read: None,
            prompt: &LEAVE_PICK,
        }),
        benefit: &EffectStage::Replace(|_, _| Replace::PreventLeave),
    }),
};

/// Inherited `[End of Opponent's Turn]`: "Place 1 [Doomsday Clock] from this Digimon's digivolution
/// cards in the battle area" (Q2899 — THIS card itself qualifies, it is a [Doomsday Clock] sitting in
/// the digivolution cards). Mandatory (no "you may"), so no activation gate; the pick only chooses
/// WHICH clock when several are buried, and auto-resolves for the single-candidate norm.
///
/// The placement runs on `Op::PlaceUnderOptionInBattle`, which routes through the same
/// `Sim::enter_option_in_battle` choke as the ＜Delay＞ / trash / hand placements — a §16-17
/// PLACEMENT, not a §7-1 play (no cost, no `[On Play]`), which is what promotes the buried clocks
/// into the `[Start of Your Turn]` win condition's 4 placed [Doomsday Clock]s.
fn inherited_place_from_dvc(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    // "this Digimon's digivolution cards" — everything strictly BELOW the carrier's top card.
    let Some((p, zone, ix)) = crate::find_field_instance(ctx.game, &me) else {
        return Ok(Outcome::Nothing);
    };
    let host_inst = match zone {
        FieldZone::Battle => ctx.game.battle(p).nth(ix),
        FieldZone::Breeding => ctx.game.breeding(p).nth(ix),
    };
    let Some(host_inst) = host_inst else {
        return Ok(Outcome::Nothing);
    };
    let cands: Vec<(usize, CardId)> = host_inst
        .under_cards_with_ids(ctx.registry)
        .filter(|(_, _source_id, d)| query::PRINTED_3.matches(d))
        .map(|(i, source_id, _d)| (i, source_id.to_string()))
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(card) = ctx
        .choose_under_locations_prompt(
            &cands
                .iter()
                .map(|&(position, _)| (me.clone(), position))
                .collect::<Vec<_>>(),
            (1, 1),
            &PLACE_CLOCK,
        )?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::PlaceUnderOptionInBattle {
        card,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT17-100",
    name: "終末のトケイ",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-hand",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Add this card to the hand.",
                "【セキュリティ】このカードを手札に加える。",
                "【安全區】將這張卡片加入手牌。",
                "【安防】此卡牌加入手牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Play 1 [Diaboromon] Token without paying the cost. Then, place this card as the bottom digivolution card of 1 your Digimon with [Diaboromon] in its name and without [Doomsday Clock] in its digivolution cards. (Digimon/Cost 14/Lv. 6/White/Mega/Unknown/Unidentified/3000 DP)",
                "【メイン】「ディアボロモン」（デジモン・14コスト・Lv.6・白・究極体・不明・種族不明・DP3000）のトークン1体をコストを支払わずに登場させる。その後、このカードを進化元に「終末のトケイ」がない名称に「ディアボロモン」を含む自分のデジモン1体の進化元の下に置く。",
                "【主要】使1隻「超惡魔獸」（數碼寶貝・14消耗值・Lv.6・白・究極體・不明・種族不明・DP3000）的指示物不需耗費消耗值即可登場。之後，將這張卡片放置在我方1隻進化元中沒有「終末之鐘」名稱包含「超惡魔獸」的數碼寶貝的進化元下面。",
                "【主要】不支付费用登场1只“超恶魔兽”（数码宝贝·费用14·Lv.6·白色·究极体·不明·种族不明·DP3000）的替代卡。此后，将此卡牌置于我方1只进化源中没有“末日之钟”且名称中包含“超恶魔兽”的数码宝贝进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Turn]",
                "【自分のターン開始時】",
                "【我方回合開始時】",
                "【我方的回合开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Turn] If your battle area has 4 placed [Doomsday Clock]s, you win the game.",
                "【自分のターン開始時】自分のバトルエリアに置かれている「終末のトケイ」が4枚あるなら、自分はゲームに勝利する。",
                "【我方回合開始時】若放置在我方戰鬥區的「終末之鐘」有4張，我方遊戲獲勝。",
                "【我方的回合开始时】若我方战斗区中放置有4张“末日之钟”，则我方获得胜利。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-registration-3",
            registrations: &[3],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When this Digimon would leave the battle area by an opponent's effect, by deleting 1 of your other [Diaboromon], prevent it from leaving.",
                "【お互いのターン】このデジモンが相手の効果でバトルエリアを離れるとき、他の自分の「ディアボロモン」1体を消滅させることで、離れない。",
                "【雙方回合】此數碼寶貝因對方效果將離開戰鬥區時，可消滅我方其他1隻「超惡魔獸」，使此數碼寶貝不離開。",
                "【双方的回合】当此数码宝贝因对方的效果将要离开战斗区时，可消灭我方的另1只“超恶魔兽”，并使此数码宝贝不会离开。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-registration-4",
            registrations: &[4],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[End of Opponent’s Turn]",
                "【相手のターン終了時】",
                "【對方回合結束時】",
                "【对方的回合结束时】",
            )),
            text: PromptText::new(
                "[End of Opponent’s Turn] Place 1 [Doomsday Clock] from this Digimon's digivolution cards in the battle area.",
                "【相手のターン終了時】このデジモンの進化元から、「終末のトケイ」1枚をバトルエリアに置く。",
                "【對方回合結束時】從此數碼寶貝的進化元中，將1張「終末之鐘」放置在戰鬥區。",
                "【对方的回合结束时】从此数码宝贝的进化源中，将1张“末日之钟”置于战斗区。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::ReturnThisSecurityCard])),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_use(ctx),
        }),
        Effect::new(
            When::StartOf(Phase::Unsuspend),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_turn(ctx),
            },
        ),
        Effect::staged(
            When::WouldLeave,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                stages: &INHERITED_PREVENT_LEAVE_STAGES,
            },
        ),
        Effect::new(
            When::EndOfOpponentTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_place_from_dvc(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static DIABO: CardDef = CardDef {
        number: "T-DIA",
        name: "ディアボロモン",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    static OTHER: CardDef = CardDef {
        number: "T-OTH",
        name: "Othermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        g
    }

    // [Main]: play a Diaboromon Token + place this Option under a [Diaboromon] (non-token) host.
    #[test]
    fn main_plays_token_and_places_self_under_diaboromon() {
        static BAN: CardDef = CardDef {
            number: "T-TOKEN-BAN",
            name: "Token ban",
            card_type: CardType::Digimon,
            dp: CardNumber::new(3000),
            rules: &[RuleEffect {
                active_at: ActiveAt::Top,
                turn: TurnScope::Always,
                lock: RuleLock::NoEffectDigimonPlays,
                condition: RuleEffect::UNCONDITIONAL,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![
            &BAN,
            &CARD,
            &DIABO,
            &crate::cards::card_bt2_diaboromon_token::CARD,
        ]);
        for blocked in [false, true] {
            let mut g = game();
            if blocked {
                g.players[1].battle.push(inst(2, &[BAN.number]));
            }
            g.players[0].battle.push(inst(1, &["T-DIA"])); // the [Diaboromon] host
            g.players[0].hand = vec!["BT17-100".into()];
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            });
            let mut guard = 0;
            while r == StepResult::AwaitDecision && guard < 20 {
                guard += 1;
                let kind = e.decision().expect("d").kind.selection_kind().clone();
                r = match kind {
                    DecisionKind::ChooseDigimon { options, .. } => {
                        if e.decision().unwrap().prompt.label.as_ref() == Some(&MAIN_HOST) {
                            assert_eq!(
                                options,
                                vec![1],
                                "the Token is not a legal under-card host"
                            );
                            assert_eq!(
                                e.game().players[0].battle.iter().any(|i| i
                                    .stack()
                                    .last()
                                    .map(String::as_str)
                                    == Some("BT2-Diaboromon-Token")),
                                !blocked,
                                "finish the Token attempt before choosing the independent Clock host"
                            );
                        }
                        e.answer_choice(Answer::Iids(vec![options[0]]))
                    }
                    DecisionKind::ChoosePendingEffect { options } => {
                        e.answer_choice(Answer::Number(options.len() as i32))
                    }
                    _ => e.answer_choice(Answer::Bool(true)),
                };
            }
            let c = e.committed();
            // The Doomsday Clock is the host's BOTTOM digivolution card.
            let host = c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .expect("host on field");
            assert_eq!(
                host.stack_bottom().map(String::as_str),
                Some("BT17-100"),
                "the Option was placed as the host's bottom digivolution card"
            );
            assert_eq!(r, StepResult::Idle);
            assert_eq!(c.memory, 2);
            assert_eq!(
                host.stack()
                    .iter()
                    .filter(|c| c.as_str() == "BT17-100")
                    .count(),
                1
            );
            assert!(!c.players[0].trash.iter().any(|c| c == "BT17-100"));
            // A refused Token does not block the independent placement.
            assert_eq!(
                c.players[0]
                    .battle
                    .iter()
                    .any(|i| i.stack_top().map(String::as_str) == Some("BT2-Diaboromon-Token")),
                !blocked,
                "a Diaboromon Token was played only when permitted"
            );
        }
    }

    // [Start of Your Turn] N5: 4 placed [Doomsday Clock]s in the battle area → win the game.
    // Driven through the real Engine: phase = Unsuspend, `AdvancePhase` fires `[Start of Your Turn]`.
    #[test]
    fn four_placed_doomsday_clocks_win_the_game() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.phase = Phase::Unsuspend; // [Start of Your Turn] fires at the start of Unsuspend
        // 4 placed Doomsday Clock Options in p0's battle area.
        for iid in 1..=4u32 {
            g.players[0]
                .battle
                .push(inst(iid, &["BT17-100"]).with_effect_placement());
        }
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                // Picker (4 clock instances): default queue order.
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            e.committed().winner(),
            Some(0),
            "4 placed [Doomsday Clock]s → controller 0 wins"
        );
    }

    // REVERT-PROOF: 3 placed clocks do NOT win.
    #[test]
    fn three_placed_clocks_do_not_win() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = game();
        g.phase = Phase::Unsuspend;
        for iid in 1..=3u32 {
            g.players[0]
                .battle
                .push(inst(iid, &["BT17-100"]).with_effect_placement());
        }
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            e.committed().winner(),
            None,
            "only 3 placed clocks → no win"
        );
    }

    // Inherited [All Turns]: an OPPONENT effect would delete the [Diaboromon] carrier → delete another
    // of your [Diaboromon] to prevent it. Driven through a real opponent `[Main]` deleter effect.
    #[test]
    fn inherited_prevents_leave_by_deleting_another_diaboromon() {
        // An opponent Digimon whose `[Main]` deletes p0's carrier (iid 1) by effect (by_player = p1).
        static OPP_DELETER: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DIABO, &OTHER, &OPP_DELETER]);
        let mut g = game();
        g.turn = 1; // opponent's turn → the deleter's [Main] is p1's effect
        g.memory = -3;
        // The carrier (a Diaboromon with BT17-100 buried) — its inherited prevent is live for p0.
        g.players[0].battle.push(inst(1, &["BT17-100", "T-DIA"]));
        // Another of your [Diaboromon] to sacrifice.
        g.players[0].battle.push(inst(2, &["T-DIA"]));
        // The opponent's deleter.
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // opt into the prevent
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        // The carrier survived (deletion prevented); the OTHER Diaboromon (iid 2) was sacrificed.
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 1),
            "carrier survived (prevent)"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the other [Diaboromon] was deleted as the cost"
        );
    }

    /// A second [Doomsday Clock] print used to prove the placement is a §16-17 PLACEMENT and not a
    /// §7-1 play: its `[On Play]` box would trash p0's security top, which must NOT happen.
    static FAKE_CLOCK: CardDef = CardDef {
        number: "T-DDC",
        name: "終末のトケイ",
        card_type: CardType::Option,
        colors: &[Color::Black],
        play_cost: CardNumber::new(3),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |_| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashSecurityTop { player: 0, n: 1 },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn opponent_turn_game() -> Game {
        let mut g = Game::new();
        g.turn = 1; // the opponent's turn (relative to p0) — [End of Opponent's Turn] fires for p0
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0; // §6-6-4 postpone so AdvancePhase ends the turn cleanly
        g.next_iid = 50;
        g.players[0].deck = vec!["T-DIA".into(), "T-DIA".into()];
        g.players[1].deck = vec!["T-DIA".into(), "T-DIA".into()];
        g
    }

    // Inherited [End of Opponent's Turn]: the buried [Doomsday Clock] leaves the carrier's
    // digivolution cards and becomes a PLACED Option in the battle area (Q2899 — this very card).
    #[test]
    fn inherited_end_of_opponent_turn_places_buried_clock_in_battle() {
        let reg = Registry::new(vec![&CARD, &DIABO]);
        let mut g = opponent_turn_game();
        // The carrier: a [Diaboromon] with this Doomsday Clock as its (only) digivolution card.
        g.players[0].battle.push(inst(1, &["BT17-100", "T-DIA"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                Some(DecisionKind::ChooseCards { options, .. }) => {
                    e.answer_choice(Answer::Indices(vec![options.len().saturating_sub(1)]))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let carrier = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("carrier still on the field");
        assert_eq!(
            carrier.stack().len(),
            1,
            "the clock left the carrier's digivolution cards (1 card fewer)"
        );
        assert_eq!(
            carrier.stack_bottom().map(String::as_str),
            Some("T-DIA"),
            "only the Digimon itself remains in the carrier's stack"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid != 1 && i.stack() == ["BT17-100"]),
            "a placed [Doomsday Clock] Option instance is now in the battle area"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "BT17-100"),
            "the clock was PLACED, not trashed"
        );
    }

    // The placement is NOT a play (§16-17 vs §7-1): the placed Option's `[On Play]` must not fire.
    #[test]
    fn placed_clock_does_not_trigger_on_play() {
        let reg = Registry::new(vec![&CARD, &DIABO, &FAKE_CLOCK]);
        let mut g = opponent_turn_game();
        // BT17-100 (index 1) carries the inherited box; T-DDC (index 0) is the second buried clock
        // and the one the pick chooses — its `[On Play]` would trash p0's security top.
        g.players[0]
            .battle
            .push(inst(1, &["T-DDC", "BT17-100", "T-DIA"]));
        g.players[0].security = vec!["T-DIA".into(), "T-DIA".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChoosePendingEffect { options }) => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // Choose the FIRST candidate (stack index 0 = T-DDC, the [On Play] print).
                Some(DecisionKind::ChooseCards { .. }) => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.stack() == ["T-DDC"]),
            "the chosen clock was placed in the battle area"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["BT17-100".to_string(), "T-DIA".to_string()]),
            "only the chosen clock left the digivolution cards"
        );
        assert_eq!(
            c.players[0].security.len(),
            2,
            "placed ≠ played: the Option's [On Play] did NOT fire (security untouched)"
        );
    }

    // Direction: `[End of Opponent's Turn]` — the carrier's OWN turn ending must not place anything.
    #[test]
    fn inherited_place_does_not_fire_at_the_end_of_your_own_turn() {
        let reg = Registry::new(vec![&CARD, &DIABO]);
        let mut g = opponent_turn_game();
        g.turn = 0; // p0's own turn is the one ending
        g.players[0].battle.push(inst(1, &["BT17-100", "T-DIA"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].battle.len(),
            1,
            "your own turn ending is not [End of Opponent's Turn] — nothing placed"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(2),
            "the clock stayed buried"
        );
    }

    // Zero-panic contract of `Op::PlaceUnderOptionInBattle`: unknown host / an index that is not
    // strictly below the top / a non-Option card at that index are all silent no-ops.
    #[test]
    fn place_under_option_out_of_range_is_a_no_op() {
        static BAD_OPS: CardDef = CardDef {
            number: "T-BAD",
            name: "Badmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![
                            // unknown host
                            crate::OpData::PlaceUnderOptionInBattle {
                                card: crate::SelectedUnderCardData::test_selected(
                                    ctx.game.test_reference(999),
                                    0,
                                ),
                            },
                            // index == the TOP card of iid 1 (not a digivolution card)
                            crate::OpData::PlaceUnderOptionInBattle {
                                card: crate::SelectedUnderCardData::test_selected(
                                    ctx.game.test_reference(1),
                                    1,
                                ),
                            },
                            // wildly out of range
                            crate::OpData::PlaceUnderOptionInBattle {
                                card: crate::SelectedUnderCardData::test_selected(
                                    ctx.game.test_reference(1),
                                    99,
                                ),
                            },
                            // the under-card at index 0 of iid 2 is a DIGIMON, not an Option
                            crate::OpData::PlaceUnderOptionInBattle {
                                card: crate::SelectedUnderCardData::test_selected(
                                    ctx.game.test_reference(2),
                                    0,
                                ),
                            },
                        ]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DIABO, &OTHER, &BAD_OPS]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["BT17-100", "T-DIA"]));
        g.players[0].battle.push(inst(2, &["T-OTH", "T-DIA"]));
        g.players[0].battle.push(inst(3, &["T-BAD"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 3 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert_eq!(c.players[0].battle.len(), 3, "nothing was placed");
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack().len()),
            Some(2),
            "the clock stayed under its host"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 2)
                .map(|i| i.stack().len()),
            Some(2),
            "the non-Option under-card stayed put"
        );
    }

    // box0 [Security]: add this card to the owner's hand.
    #[test]
    fn security_adds_self_to_hand() {
        let reg = Registry::new(vec![&CARD, &OTHER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.memory = 0;
        g.next_iid = 50;
        g.players[1].battle.push(inst(1, &["T-OTH"]));
        g.players[0].security = vec!["BT17-100".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert!(
            e.committed().players[0]
                .hand
                .iter()
                .any(|x| x == "BT17-100"),
            "Doomsday Clock was added to hand from security"
        );
    }

    // §15-7-2 (Q5599): the other [Diaboromon] can't be deleted by effects, so the prevention's
    // cost goes unpaid and the carrier leaves after all.
    #[test]
    fn an_undeletable_diaboromon_lets_the_carrier_leave() {
        static OPP_DELETER2: CardDef = CardDef {
            number: "T-DEL",
            name: "Delmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            effects: &[Effect::new(
                When::Main,
                EffectBox {
                    turn: TurnScope::Unmarked,
                    active_at: EffectLocation::Top,
                    uses_per_turn: 0,
                    condition: None,
                    run: |ctx| {
                        Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Delete {
                            iid: ctx.game.test_reference(1),
                        }]))
                    },
                },
            )],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &DIABO, &OTHER, &OPP_DELETER2]);
        let mut g = game();
        g.turn = 1;
        g.memory = -3;
        g.players[0].battle.push(inst(1, &["BT17-100", "T-DIA"]));
        let mut sac = inst(2, &["T-DIA"]);
        sac.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DeletionByEffects),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle.push(sac);
        g.players[1].battle.push(inst(9, &["T-DEL"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::ActivateMain { iid: 9 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    e.answer_choice(Answer::Iids(vec![options.first().copied().unwrap_or(0)]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(guard < 20, "the decision loop terminated");
        let c = e.committed();
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the immune [Diaboromon] survived — the cost went unpaid"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "§15-7-2: an unpaid cost buys no prevention — the carrier left"
        );
    }
}
