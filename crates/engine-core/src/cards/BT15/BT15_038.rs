//! BT15-038 Angewomon ACE（エンジェウーモンACE） — Digimon / Yellow / Lv.5 / DP 7000 / play 4 / digivolve Yellow 3 from
//!   Lv.4 / Ultimate / Vaccine / [Archangel].
//! [Effect]
//!   {Hand}[Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without
//!     paying the cost.)
//!   [On Play] [When Digivolving] By trashing the top or bottom card of your security stack, 1 of your
//!     opponent's Digimon gets -6000 DP until the end of their turn.
//!   [All Turns] [Once Per Turn] When a card is removed from your security stack, if you have 3 or
//!     fewer security cards, ＜Recovery +1 (Deck)＞.
//! [Special Rule] ＜Overflow (-3)＞ (As this card moves from the battle area or under a card to another
//!   area, lose 3 memory.)
//! [Inherited] (none)
//! [Security] (none)
//!
//! - effect[0] `{Hand}[Counter]` ＜Blast Digivolve＞ (§16-26, BT14-014 template): pick one controller
//!   Digimon meeting a printed line (only the COST is waived) and digivolve it into this card free.
//!
//! - effect[1]/[2] `[On Play]`/`[When Digivolving]` (same run, §15-7-2): the optional cost "trash the
//!   top OR bottom card of your security stack" → 1 opponent Digimon -6000 DP until the end of their
//!   turn. Labeled yes/no gate (offered whenever there is a security card to trash — §15-7-5: an
//!   opponent with no Digimon does not withhold it), top-vs-
//!   bottom end pick (skipped at 1 security card), the cost trash, then the target pick.
//!
//! References: §2-3-1-4, §4-19.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt15_038::COST_GATE;
use crate::decision::prompt::catalog::bt15_038::END_PICK;
use crate::decision::prompt::catalog::bt15_038::MODE_BOTTOM;
use crate::decision::prompt::catalog::bt15_038::MODE_TOP;
use crate::decision::prompt::catalog::bt15_038::TARGET_PICK;

fn hand_counter_blast(ctx: &Ctx) -> RunResult {
    let sources = ctx.blast_digivolve_sources("BT15-038");
    if sources.is_empty() {
        return Ok(Outcome::Nothing);
    }
    // ＜Blast Digivolve＞ "may digivolve" → OPTIONAL pick; declining the sole hand counter declines
    // the counter itself (single-counter collapse, BT14-014).
    let Some(target) = ctx
        .pick_from_iids_prompt(sources, 0, 1, &BLAST_DIGIVOLVE_PROMPT)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::BlastDigivolve {
        target,
        hand_index: match ctx.activating_hand_idx() {
            Some(index) => index,
            None => return Ok(Outcome::Nothing),
        },
        payment: Payment::WithoutPaying,
    }]))
}

static ON_PLAY_OR_DIGIVOLVING_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashOwnSecurityEnd {
        may_decline: false,
        prompt: &END_PICK,
        top_label: &MODE_TOP,
        bottom_label: &MODE_BOTTOM,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-7-2: the target is chosen only once the cost was actually paid.
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TARGET_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -6000,
            duration: common::until_their_turn_end(ctx),
        }]))
    }),
});

fn on_security_removed_recovery(ctx: &Ctx) -> RunResult {
    let Event::SecurityRemoved { ref players, .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if !players.contains(&ctx.controller) {
        return Ok(Outcome::Nothing); // "YOUR security stack" only
    }
    // "if you have 3 or fewer security cards" — read the live count (post-removal).
    let player = ctx.controller;
    let sec_len = ctx.game.security_len(player);
    if sec_len > 3 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::ToSecurityFromDeck {
        player,
        n: 1,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT15-038",
    name: "エンジェウーモンACE",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(4),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::ARCHANGEL],
    also_named: &["エンジェウーモン"],
    properties: &[Property::BlastDigivolve, Property::Overflow(3)],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "{Hand} [Counter]",
                "［手札］【カウンター】",
                "［手牌］【反擊】",
                "[手牌]【反击】",
            )),
            text: PromptText::new(
                "{Hand} [Counter] ＜Blast Digivolve＞ (One of your Digimon may digivolve into this card without paying the cost.)",
                "［手札］【カウンター】≪ブラスト進化≫（自分のデジモンをこのカードにコストを支払わずに進化できる）",
                "［手牌］【反擊】《BLAST進化》（我方數碼寶貝不需耗費消耗值即可進化成這張卡片）",
                "[手牌]【反击】《突风进化》（我方的数码宝贝可以不支付费用进化成此卡牌）",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1, 2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] By trashing the top or bottom card of your security stack, 1 of your opponent's Digimon gets -6000 DP until the end of their turn.",
                "【登場時】【進化時】自分のセキュリティを上か下から1枚破棄することで、相手のターン終了まで、相手のデジモン1体をDP-6000。",
                "【登場時】【進化時】從我方安全區上面或下面廢除1張卡片，在對方回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【登场时】【进化时】可丢弃我方安防区最上方或最下方的1张卡牌，直到对方的回合结束为止，对方1只数码宝贝的DP-6000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[3],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns] [Once Per Turn]",
                "【お互いのターン】［ターンに1回］",
                "【雙方回合】［每回合1次］",
                "【双方的回合】[每回合1次]",
            )),
            text: PromptText::new(
                "[All Turns] [Once Per Turn] When a card is removed from your security stack, if you have 3 or fewer security cards, ＜Recovery +1 (Deck)＞.",
                "【お互いのターン】［ターンに1回］自分のセキュリティが減ったとき、自分のセキュリティが3枚以下なら、≪リカバリー+1《デッキ》≫。",
                "【雙方回合】［每回合1次］我方安全區卡片減少時，若我方安全區卡片在3張以下，《復活+1《卡組》》。",
                "【双方的回合】[每回合1次]当我方的安防卡牌减少时，若我方持有的安防卡牌不多于3张，则《恢复+1〈卡组〉》。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::Counter,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| hand_counter_blast(ctx),
            },
        ),
        Effect::staged(
            When::OnPlay,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::staged(
            When::WhenDigivolving,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_PLAY_OR_DIGIVOLVING_STAGES,
            },
        ),
        Effect::new(
            When::WhenSecurityRemoved,
            EffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| on_security_removed_recovery(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static YELLOW4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "OppDmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    #[test]
    fn icons_and_ace_name_alias() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.players[0].battle.push(inst(1, &["BT15-038"], false));
        assert!(crate::has_keyword(&g, &reg, 1, Property::BlastDigivolve));
        assert!(CARD.properties.contains(&Property::Overflow(3)));
        assert!(crate::test_name_is(&CARD, "エンジェウーモン"));
        assert!(crate::test_name_is(&CARD, "エンジェウーモンACE"));
    }

    // [When Digivolving]: digivolve onto a Yellow Lv.4 → trash top security → opp -6000;
    // the removal then triggers ＜Recovery +1＞ (≤3 security after the trash).
    #[test]
    fn when_digivolving_trashes_security_debuffs_then_recovery() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &OPP_D, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y4"], false)); // a Yellow Lv.4 source
        g.players[0].hand = vec!["BT15-038".into()];
        // 3 security → after the trash 2 (≤3) → ＜Recovery +1＞ pushes from deck → back to 3.
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()),
        ];
        g.players[0].deck = vec!["T-REC".into(), "T-FILL".into()]; // a card for ＜Recovery＞ (deck top = tail)
        g.players[1].battle.push(inst(9, &["T-OPPD"], false)); // 11000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // TOP
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 9), 5000, "11000 - 6000");
        // Trashed 1 (3→2) then ＜Recovery +1＞ (2→3) since ≤3 after removal.
        assert_eq!(
            c.players[0].security.len(),
            3,
            "＜Recovery +1＞ restored a security card"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-TOP"),
            "the trashed top is in the trash"
        );
    }

    // [On Play]: trash top security → opp -6000; the removal then triggers ＜Recovery +1＞ (≤3 after).
    #[test]
    fn on_play_trashes_security_debuffs_then_recovery() {
        let reg = Registry::new(vec![&CARD, &OPP_D, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-038".into()];
        g.players[0].security = vec![
            SecCard::down("T-FILL".into()),
            SecCard::down("T-FILL".into()),
            SecCard::down("T-TOP".into()),
        ];
        g.players[0].deck = vec!["T-REC".into(), "T-FILL".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(crate::effective_dp(c, &reg, 9), 5000, "11000 - 6000");
        assert_eq!(
            c.players[0].security.len(),
            3,
            "＜Recovery +1＞ restored a security card"
        );
    }

    // §15-7-5: the security-trash cost is payable, so the gate is offered with no opponent Digimon
    // to debuff — the security card is really trashed and the debuff half finds nothing.
    #[test]
    fn the_trash_gate_is_offered_with_no_opponent_digimon() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &OPP_D, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 4;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-038".into()];
        // 5 security so the ＜Recovery＞ box below stays quiet and the count is easy to read.
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 5];
        // the opponent controls no Digimon
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 0, idx: 0 }),
            StepResult::AwaitDecision,
            "a security card exists, so the cost is payable and the gate is asked"
        );
        let d = e.decision().expect("the gate");
        assert!(matches!(d.kind, DecisionKind::Optional { .. }));
        assert_eq!(d.prompt.intent, PickIntent::MayActivate);
        let mut r = e.answer_choice(crate::card_test_choices::first_complete_selection(
            &e.decision().unwrap().kind,
        ));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)), // TOP
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            4,
            "the security card really was trashed (5 → 4, no ＜Recovery＞ above 3)"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [All Turns][OPT]: with >3 security after the removal, NO ＜Recovery＞.
    #[test]
    fn no_recovery_above_three_security() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &OPP_D, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y4"], false));
        g.players[0].hand = vec!["BT15-038".into()];
        // 5 security → after the trash 4 (>3) → no Recovery.
        g.players[0].security = vec![SecCard::down("T-FILL".into()); 5];
        g.players[0].deck = vec!["T-REC".into()];
        g.players[1].battle.push(inst(9, &["T-OPPD"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 25 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert_eq!(
            c.players[0].security.len(),
            4,
            "5 → 4 (trash only, no Recovery, >3)"
        );
    }

    // {Hand}[Counter] ＜Blast Digivolve＞: a controller Digimon digivolves into Angewomon free at the
    // counter window when the opponent attacks.
    #[test]
    fn blast_digivolve_from_hand_counter() {
        let reg = Registry::new(vec![&CARD, &YELLOW4, &OPP_D, &FILLER]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn — they attack; p0 counters
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 0;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y4"], false)); // p0's blast source
        g.players[0].hand = vec!["BT15-038".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        g.players[1].battle.push(inst(20, &["T-OPPD"], false)); // attacker
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 20,
            target: crate::AttackTargetData::Player,
        });
        assert_eq!(r, StepResult::AwaitDecision);
        // §11-3-1: the counter window IS the declaration — take the only offer.
        r = e.answer_choice(Answer::Indices(vec![0]));
        let mut guard = 0;
        let mut blasted = false;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("d");
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&1) && !blasted => {
                    blasted = true;
                    e.answer_choice(Answer::Iids(vec![1])) // blast source
                }
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&9) => {
                    e.answer_choice(Answer::Iids(vec![9]))
                }
                DecisionKind::ChooseMode { .. } => e.answer_choice(Answer::Number(0)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.iid == 1 && i.stack_top().map(String::as_str) == Some("BT15-038")),
            "the source digivolved into Angewomon ACE via {{Hand}}[Counter] ＜Blast Digivolve＞"
        );
    }
}
