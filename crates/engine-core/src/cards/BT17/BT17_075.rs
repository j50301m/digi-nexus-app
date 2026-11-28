//! BT17-075 Eosmon（エオスモン） — Digimon / White / Lv.5 / DP 6000 / play 6 / Ultimate / Unknown / [Unknown].
//! Special Digivolution Condition: [Digivolve] Lv.4 [Eosmon]: Cost 3
//! Effect: [On Play] [When Digivolving] Your opponent may play 1 Tamer card from their hand without
//!           paying the cost. If this effect didn't play, you may play 1 white Tamer card with a play
//!           cost of 4 or less from your hand without paying the cost. Then, ＜De-Digivolve 1＞ 1 of
//!           your opponent's Digimon for every 2 Tamers.
//! Inherited: [Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, you may switch the
//!           target of attack to 1 of your [Eosmon].
//! Security: (none)
//! Q&A:
//!   Q2842 — the inherited switch may re-target an UNSUSPENDED [Eosmon] too.
//!   Q2843 — the "Then, ＜De-Digivolve 1＞ … for every 2 Tamers" runs REGARDLESS of whether a Tamer was
//!     played by either player.
//!
//! References: Q1816, Q2173, Q2216, Q2982, Q3521, Q3522, §4-24-1.

use crate::card_query::catalog::bt17_075 as query;
use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt17_075::OPP_PLAY_GATE;

use crate::decision::prompt::catalog::bt17_075::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt17_075::SWITCH_PROMPT;

/// "a white Tamer card with a play cost of 4 or less."
fn white_tamer_le4(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Tamer
        && d.printed_colors().contains(&Color::White)
        && d.is_play_cost_at_most(4)
}

/// Every Tamer in either battle area. "テイマー2体ごとに / for every 2 Tamers" names no
/// controller, and §4-24-1 "ごとに" only references a number — it adds no possessive of its own.
/// Official templating spells a restriction out when it means one (BT2-041 / BT12-043 "自分の
/// テイマー", BT9-018 "相手のテイマー"). Evidence A- (strong text, no direct ruling).
fn field_tamer_count(ctx: &Ctx) -> usize {
    [0, 1]
        .into_iter()
        .flat_map(|p| ctx.game.battle(p))
        .filter(|i| top_card_def(ctx.game, ctx.registry, i.iid()).is_some_and(|d| d.is_tamer()))
        .count()
}

/// (iii) "Then, ＜De-Digivolve 1＞ 1 of your opponent's Digimon for every 2 Tamers" — Q2843: runs
/// whether or not a Tamer was played. floor(Tamers / 2) rounds of "choose 1, ＜De-Digivolve 1＞ it",
/// each round choosing on the board the previous one left (Q2982); the same Digimon may be chosen
/// again while it is still a legal target (Q3521/Q3522). No "may": §16-12 makes ＜De-Digivolve＞
/// mandatory and §1-3-2 asks for as many as possible, so each round's choice is forced.
fn de_digivolve_per_two_tamers(ctx: &Ctx) -> RunResult {
    repeat_de_digivolve_1(ctx, field_tamer_count(ctx) / 2, &DEDIGIVOLVE_PICK)
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    let opp = 1 - p;
    // The opponent answers only their own private hand question.
    let chosen = ctx.for_play(
        opp,
        CardZone::Hand,
        ctx.pick_zone_cards_for_prompt(
            opp,
            opp,
            CardZone::Hand,
            CardFilter::any().card_type(CardType::Tamer),
            0,
            1,
            &OPP_PLAY_GATE,
        ),
    )?;
    let Some(&index) = chosen.first() else {
        return own_play_then_de_digivolve(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::PlayCardFromZone {
            player: opp,
            zone: Zone::Hand,
            index,
            payment: Payment::WithoutPaying,
            trigger_on_play: true,
            then_grant: None,
            enters_suspended: false,
        }],
        |ctx, applied| {
            if applied.played().is_empty() {
                own_play_then_de_digivolve(ctx)
            } else {
                de_digivolve_per_two_tamers(ctx)
            }
        },
    ))
}

fn own_play_then_de_digivolve(ctx: &Ctx) -> RunResult {
    match pick_free_play_from_zones_step(ctx, &[Zone::Hand], white_tamer_le4)? {
        Some(play) => Ok(Outcome::then_sequence(vec![play], |ctx, _| {
            de_digivolve_per_two_tamers(ctx)
        })),
        None => de_digivolve_per_two_tamers(ctx),
    }
}

fn inherited_switch(ctx: &Ctx) -> RunResult {
    if ctx.game.turn() == ctx.controller {
        return Ok(Outcome::Nothing); // [Opponent's Turn]
    }
    let opts: Vec<Iid> =
        ctx.all_digimons(Filter::your_digimon().matches_name(&query::NAME_EXACT_EOSMON));
    if opts.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let chosen = ctx.pick_from_iids_prompt(opts, 0, 1, &SWITCH_PROMPT)?;
    match chosen.first() {
        Some(iid) => Ok(Outcome::Sequence(vec![Op::SwitchAttackTarget {
            target: AttackTarget::Digimon(iid.clone()),
        }])),
        None => Ok(Outcome::Nothing),
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT17-075",
    name: "エオスモン",
    card_type: CardType::Digimon,
    traits: &[crate::TypeTrait::UNKNOWN],
    colors: &[Color::White],
    attribute: Attribute::Unknown,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(6),
    // [Special Digivolution Condition] [Digivolve] Lv.4 [Eosmon]: Cost 3.
    digivolve: &[DigivolveReq {
        name_exact: Some("エオスモン"),
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Your opponent may play 1 Tamer card from their hand without paying the cost. If this effect didn't play, you may play 1 white Tamer card with a play cost of 4 or less from your hand without paying the cost. Then, ＜De-Digivolve 1＞ 1 of your opponent's Digimon for every 2 Tamers.",
                "【登場時】【進化時】相手は相手の手札から、テイマーカード1枚をコストを支払わずに登場できる。この効果で登場しなかったなら、自分の手札から、白の登場コスト4以下のテイマーカード1枚をコストを支払わずに登場できる。その後、相手のデジモン1体をテイマー2体ごとに、≪退化1≫。",
                "【登場時】【進化時】對方從對方手牌中，1張馴獸師卡不需耗費消耗值即可登場。若以此效果沒有登場，從我方手牌中，1張白色登場消耗值4以下的馴獸師卡不需耗費消耗值即可登場。之後，每有2隻馴獸師，將對方1隻數碼寶貝《退化1》。",
                "【登场时】【进化时】对方可以从其手牌中，不支付费用登场1张驯兽师卡牌。若通过此效果没有登场，则可以从我方的手牌中，不支付费用登场1张登场费用不高于4的白色驯兽师卡牌。此后，场上每存在2张驯兽师，将对方的1只数码宝贝《退化1》。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[Opponent's Turn] [Once Per Turn]",
                "【相手のターン】[ターンに1回]",
                "【對方回合】［每回合1次］",
                "【对方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[Opponent's Turn] [Once Per Turn] When an opponent's Digimon attacks, you may switch the target of attack to 1 of your [Eosmon].",
                "【相手のターン】[ターンに1回]相手のデジモンがアタックしたとき、アタックの対象を自分の「エオスモン」1体に変更できる。",
                "【對方回合】［每回合1次］對方的數碼寶貝攻擊時，可將攻擊對象變為我方1隻「厄俄斯獸」。",
                "【对方的回合】[每回合1次]当对方的数码宝贝进行攻击时，可以将攻击对象变更为我方的1只“厄俄斯兽”。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenOpponentAttacks,
            EffectBox {
                turn: TurnScope::OpponentTurn,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_switch(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static EOSMON4: CardDef = CardDef {
        number: "T-E4",
        name: "エオスモン",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static WHITE_TAMER: CardDef = CardDef {
        number: "T-WT",
        name: "Whitemon Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::White],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE5: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(7),
        digivolve: &[DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 0,
            ..DigivolveReq::EMPTY
        }],
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::White],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn tamer_inst(iid: crate::Iid, card: &str) -> Instance {
        inst(iid, &[card])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g
    }

    #[test]
    fn special_line_present() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("エオスモン") && r.level == Some(4) && r.cost == 3)
        );
    }

    // [On Play]: opponent declines → you play your white Tamer free; then ＜De-Digivolve 1＞ per 2 Tamers.
    #[test]
    fn opp_declines_you_play_then_dedigivolve_per_2_tamers() {
        let reg = Registry::new(vec![&CARD, &EOSMON4, &WHITE_TAMER, &FOE5, &FILLER]);
        let mut g = game();
        // p0 already has 3 field Tamers (so after playing 1 more → 4 → 2 De-Digivolves).
        g.players[0].battle.push(tamer_inst(1, "T-WT"));
        g.players[0].battle.push(tamer_inst(2, "T-WT"));
        g.players[0].battle.push(tamer_inst(3, "T-WT"));
        g.players[0].hand = vec!["BT17-075".into(), "T-WT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec![]; // opponent has no Tamer → can't play (declines)
        // two opponent Digimon with digivolution cards to De-Digivolve.
        g.players[1].battle.push(inst(10, &["T-F5", "T-F5"]));
        g.players[1].battle.push(inst(11, &["T-F5", "T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        let mut round = 0usize;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            let chooser = d.chooser;
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play your white Tamer
                // The opponent's optional play (chooser 1, min 0) declines; YOUR white-Tamer pick
                // (chooser 0, forced min 1) takes index 0.
                DecisionKind::ChooseCards { .. } if chooser == 1 => {
                    e.answer_choice(Answer::Indices(vec![]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // One target per round; walk the options so each opponent takes one peel.
                    let pick = options.get(round % options.len().max(1)).copied();
                    round += 1;
                    e.answer_choice(Answer::Iids(pick.into_iter().collect()))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        // your white Tamer was played → 4 Tamers → 2 De-Digivolves; each peels a digivolution card.
        let dv10 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .map(|i| i.stack().len())
            .unwrap_or(0);
        let dv11 = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 11)
            .map(|i| i.stack().len())
            .unwrap_or(0);
        assert!(
            dv10 == 1 && dv11 == 1,
            "both opponent Digimon were De-Digivolved (2 = 4 Tamers / 2)"
        );
    }

    /// Drive an `[On Play]` of BT17-075 that plays no Tamer on either side, and report the
    /// ＜De-Digivolve＞ pick's `max` (0 when the count never reached 2, so no pick was offered).
    /// Play the card and answer everything, returning the committed game and the NUMBER of
    /// ＜De-Digivolve＞ rounds the effect asked for. Each round is its own single-target window, so
    /// the round count is what "1 for every 2 Tamers" means; the answers walk the options
    /// round-robin so each opponent Digimon takes at most one peel per pass.
    fn play_and_read_dedigivolve_cap(g: Game, reg: &Registry) -> (Game, u8) {
        let mut e = Engine::new(g, reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut rounds = 0u8;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, max, .. } => {
                    let pick: Vec<crate::Iid> = options
                        .get(rounds as usize % options.len().max(1))
                        .copied()
                        .into_iter()
                        .take(max as usize)
                        .collect();
                    rounds += 1;
                    e.answer_choice(Answer::Iids(pick))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        (e.committed().clone(), rounds)
    }

    fn digivolution_len(g: &Game, iid: crate::Iid) -> usize {
        g.players[1]
            .battle
            .iter()
            .find(|i| i.iid == iid)
            .map(|i| i.stack().len())
            .unwrap_or(0)
    }

    // "for every 2 Tamers" has no controller: 1 Tamer each side = 2 = one ＜De-Digivolve 1＞.
    #[test]
    fn one_tamer_each_side_is_one_de_digivolve() {
        let reg = Registry::new(vec![&CARD, &WHITE_TAMER, &FOE5, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(tamer_inst(1, "T-WT"));
        g.players[1].battle.push(tamer_inst(2, "T-WT"));
        g.players[0].hand = vec!["BT17-075".into()]; // nothing else to play
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec![]; // the opponent has no Tamer to play
        g.players[1].battle.push(inst(10, &["T-F5", "T-F5"]));
        let (c, cap) = play_and_read_dedigivolve_cap(g, &reg);
        assert_eq!(cap, 1, "2 Tamers on the field = 1 ＜De-Digivolve 1＞ round");
        assert_eq!(digivolution_len(&c, 10), 1, "one digivolution card peeled");
    }

    // §16-12 ＜De-Digivolve＞ is "Mandatory (can't choose to trash 0)" and the clause carries no
    // "may", so §1-3-2 forces as many targets as the count allows: the window is min == max and an
    // empty answer is not one the engine accepts.
    #[test]
    fn the_de_digivolve_window_is_forced_not_up_to() {
        let reg = Registry::new(vec![&CARD, &WHITE_TAMER, &FOE5, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(tamer_inst(1, "T-WT"));
        g.players[1].battle.push(tamer_inst(2, "T-WT")); // 2 Tamers → exactly 1 ＜De-Digivolve 1＞
        g.players[0].hand = vec!["BT17-075".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec![]; // neither side plays a Tamer
        g.players[1].battle.push(inst(10, &["T-F5", "T-F5"]));
        g.players[1].battle.push(inst(11, &["T-F5", "T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut window = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    window = Some((min, max));
                    assert_eq!(
                        e.answer_choice(Answer::Iids(vec![])),
                        StepResult::AwaitDecision,
                        "refusing a mandatory ＜De-Digivolve＞ must re-ask, not resolve"
                    );
                    e.answer_choice(Answer::Iids(
                        options.into_iter().take(max as usize).collect(),
                    ))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(
            window,
            Some((1, 1)),
            "1 per 2 Tamers, and it is not optional"
        );
        let c = e.committed();
        assert_eq!(
            digivolution_len(c, 10) + digivolution_len(c, 11),
            3,
            "exactly one of the two opponent Digimon lost a digivolution card"
        );
    }

    // Ruling 63: a repeated processing re-chooses every round, and §15-10-2-3's "never the same
    // card twice" governs choosing several cards AT ONCE — so with 2 rounds the player may take
    // the same Digimon both times while it is still a legal target (Q3521/Q3522, Q2982).
    #[test]
    fn the_same_digimon_may_be_chosen_again_next_round() {
        let reg = Registry::new(vec![&CARD, &WHITE_TAMER, &FOE5, &FILLER]);
        let mut g = game();
        for iid in 1..=4 {
            g.players[0].battle.push(tamer_inst(iid, "T-WT")); // 4 Tamers → 2 rounds
        }
        g.players[0].hand = vec!["BT17-075".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec![];
        // Two legal targets; iid 10 keeps a digivolution card after the first peel, so it is still
        // a legal choice for the second round.
        g.players[1]
            .battle
            .push(inst(10, &["T-F5", "T-F5", "T-F5"]));
        g.players[1].battle.push(inst(11, &["T-F5", "T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut rounds = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } => {
                    rounds += 1;
                    assert_eq!((min, max), (1, 1), "one target per round");
                    assert!(
                        options.contains(&10),
                        "round {rounds} still offers the Digimon chosen last round"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(rounds, 2, "4 Tamers = 2 rounds");
        let c = e.committed();
        // `digivolution_len` is the whole stack, so 3 cards − 2 peels = 1.
        assert_eq!(
            digivolution_len(c, 10),
            1,
            "both ＜De-Digivolve 1＞ landed on the same Digimon"
        );
        assert_eq!(digivolution_len(c, 11), 2, "the other one was never chosen");
    }

    // 3 of yours + 2 of theirs = 5 Tamers → floor(5 / 2) = 2 ＜De-Digivolve 1＞.
    #[test]
    fn three_yours_two_theirs_is_two_de_digivolves() {
        let reg = Registry::new(vec![&CARD, &WHITE_TAMER, &FOE5, &FILLER]);
        let mut g = game();
        for iid in 1..=3 {
            g.players[0].battle.push(tamer_inst(iid, "T-WT"));
        }
        g.players[1].battle.push(tamer_inst(4, "T-WT"));
        g.players[1].battle.push(tamer_inst(5, "T-WT"));
        g.players[0].hand = vec!["BT17-075".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec![];
        g.players[1].battle.push(inst(10, &["T-F5", "T-F5"]));
        g.players[1].battle.push(inst(11, &["T-F5", "T-F5"]));
        let (c, cap) = play_and_read_dedigivolve_cap(g, &reg);
        assert_eq!(
            cap, 2,
            "5 Tamers on the field = 2 ＜De-Digivolve 1＞ rounds"
        );
        assert_eq!(digivolution_len(&c, 10), 1);
        assert_eq!(digivolution_len(&c, 11), 1);
    }

    // §15-1-6: the count is taken after the plays resolve, so the Tamer the OPPONENT just played
    // for free is already standing when "Then, …" reads the board.
    #[test]
    fn the_tamer_the_opponent_just_played_is_counted() {
        let reg = Registry::new(vec![&CARD, &WHITE_TAMER, &FOE5, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(tamer_inst(1, "T-WT")); // your only Tamer
        g.players[0].hand = vec!["BT17-075".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].hand = vec!["T-WT".into()]; // the opponent WILL play it
        g.players[1].battle.push(inst(10, &["T-F5", "T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut cap = 0u8;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            let chooser = d.chooser;
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, max, .. } => {
                    cap = max;
                    e.answer_choice(Answer::Iids(
                        options.into_iter().take(max as usize).collect(),
                    ))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                // the opponent takes the free Tamer; nobody else is asked for cards here.
                DecisionKind::ChooseCards { .. } if chooser == 1 => {
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WT")),
            "the opponent played their Tamer for free"
        );
        assert_eq!(cap, 1, "your 1 + their freshly played 1 = 2 Tamers");
        assert_eq!(digivolution_len(c, 10), 1);
    }

    // box1 [When Digivolving] (same body as box0 [On Play]): opponent declines → you play your
    // white Tamer free, via a real digivolve.
    #[test]
    fn when_digivolving_you_play_white_tamer_free() {
        let reg = Registry::new(vec![&CARD, &EOSMON4, &WHITE_TAMER, &FILLER]);
        let mut g = game();
        g.players[0].battle.push(inst(1, &["T-E4"])); // Lv4 [Eosmon] source
        g.players[0].hand = vec!["BT17-075".into(), "T-WT".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3]; // §8-1-3 digivolve draw
        g.players[1].hand = vec![]; // opponent has no Tamer → declines
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 40 {
            guard += 1;
            let d = e.decision().expect("d");
            let chooser = d.chooser;
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)), // play your white Tamer
                DecisionKind::ChooseCards { .. } if chooser == 1 => {
                    e.answer_choice(Answer::Indices(vec![])) // opponent declines
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        let eos = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("エオスモン");
        assert_eq!(
            eos.stack_top().map(String::as_str),
            Some("BT17-075"),
            "digivolved"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-WT")),
            "your white Tamer was played free"
        );
    }

    // box2 inherited [Opponent's Turn][OPT] `WhenOpponentAttacks`: switches the attack target to
    // 1 of your [Eosmon]. `ActiveAt::Inherited` boxes are dormant while the card is the TOP of its
    // own stack (`for_each_stack_mod`, state.rs) — they only activate once BT17-075 is BURIED under
    // a later digivolution, carrying the box up to the carrier. Bury it under a plain Lv6 top card.
    #[test]
    fn inherited_switches_attack_target_to_eosmon() {
        static ATK: CardDef = CardDef {
            number: "T-ATK",
            name: "Atkmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(2000), // lower than EOSMON4's 4000 — dies in the redirected battle
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        static CARRIER: CardDef = CardDef {
            number: "T-CARR",
            name: "Carriermon",
            card_type: CardType::Digimon,
            colors: &[Color::White],
            level: CardNumber::new(6),
            dp: CardNumber::new(9000),
            play_cost: CardNumber::new(10),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &EOSMON4, &ATK, &CARRIER]);
        let mut g = game();
        g.turn = 1; // opponent's turn
        g.memory = -8; // keep memory on the CURRENT turn holder's side (§16-16) so the attack stays legal
        // BT17-075 buried under a carrier — the inherited window is now live for the carrier instance.
        g.players[0].battle.push(inst(1, &["BT17-075", "T-CARR"]));
        g.players[0].battle.push(inst(2, &["T-E4"])); // the switch-to target
        g.players[0].security = vec!["T-CARR".into(); 3]; // untouched if the switch redirects away from the player
        g.players[1].battle.push(inst(10, &["T-ATK"])); // the attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 10,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } => {
                    // Only your [Eosmon] (T-E4, iid 2) qualifies — not the carrier itself.
                    assert!(options.contains(&2) && !options.contains(&1));
                    e.answer_choice(Answer::Iids(vec![2]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // The attack was switched from the player onto the Eosmon Digimon: security was never
        // checked (still 3 cards), the low-DP attacker was deleted by the battle, and the Eosmon
        // survived.
        assert_eq!(
            c.players[0].security.len(),
            3,
            "no security check — the attack was redirected off the player"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the attacker lost the redirected battle against the higher-DP Eosmon"
        );
        assert!(
            c.players[0].battle.iter().any(|i| i.iid == 2),
            "the switched-to Eosmon survived"
        );
    }

    // Q2843: the "Then, ＜De-Digivolve 1＞ … for every 2 Tamers" runs whether or not a Tamer was
    // played, so the prompt the opponent reads must not price it as the cost of declining — an
    // opponent who plays a Tamer to dodge it loses the card AND takes the ＜De-Digivolve＞ anyway.
    #[test]
    fn the_opponents_prompt_prices_the_de_digivolve_as_unconditional() {
        for (lang, text, close, dedigivolve, cap) in [
            (
                "en",
                OPP_PLAY_GATE.en.as_ref(),
                ")",
                "De-Digivolve",
                "4 or less",
            ),
            (
                "ja",
                OPP_PLAY_GATE.ja.as_ref(),
                "）",
                "退化",
                "登場コスト4以下",
            ),
            (
                "zh-Hant",
                OPP_PLAY_GATE.zh_hant.as_ref(),
                "）",
                "退化",
                "登場消耗值 4 以下",
            ),
            (
                "zh-Hans",
                OPP_PLAY_GATE.zh_hans.as_ref(),
                "）",
                "退化",
                "登场费用不高于 4",
            ),
        ] {
            let end = text
                .rfind(close)
                .unwrap_or_else(|| panic!("{lang}: no conditional clause in `{text}`"));
            let at = text
                .find(dedigivolve)
                .unwrap_or_else(|| panic!("{lang}: prompt never names ＜De-Digivolve＞: {text}"));
            assert!(
                at > end,
                "{lang}: ＜De-Digivolve＞ sits inside the \"if you don't\" clause, so the prompt \
                 says declining is what causes it: {text}"
            );
            assert!(
                text.contains(cap),
                "{lang}: prompt omits the play-cost cap on the white Tamer: {text}"
            );
        }
    }
    #[test]
    fn failed_opponent_play_still_offers_own_play_before_fresh_count() {
        let reg = Registry::new(vec![&CARD, &WHITE_TAMER, &FOE5, &FILLER]);
        let mut g = game();
        g.cant_play_tamer_by_effect = Some(1); // synthetic public effect-play prohibition
        g.players[0].battle.push(tamer_inst(1, "T-WT"));
        g.players[0].hand = vec!["BT17-075".into(), "T-WT".into()];
        g.players[1].hand = vec!["T-WT".into()];
        g.players[1].battle.push(inst(10, &["T-F5", "T-F5"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut saw_own = false;
        for _ in 0..20 {
            if r != StepResult::AwaitDecision {
                break;
            }
            let d = e.decision().unwrap().clone();
            let answer = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => {
                    saw_own |= d.chooser == 0;
                    Answer::Indices(vec![0])
                }
                DecisionKind::ChooseDigimon { .. } => {
                    assert_eq!(
                        e.game().players[0]
                            .battle
                            .iter()
                            .filter(|i| i.stack_top().map(String::as_str) == Some("T-WT"))
                            .count(),
                        2
                    );
                    Answer::Iids(vec![10])
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    Answer::Number(options.len() as i32)
                }
                kind => panic!("unexpected question: {kind:?}"),
            };
            r = e.answer_choice(answer);
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            saw_own,
            "selected but failed opponent play must not suppress our fallback"
        );
        assert_eq!(e.committed().players[1].hand, vec!["T-WT".to_string()]);
        assert_eq!(digivolution_len(e.committed(), 10), 1);
    }
}
