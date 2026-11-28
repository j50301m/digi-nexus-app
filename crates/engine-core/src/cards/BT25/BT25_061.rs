//! BT25-061 Offmon（オフモン） — Digimon / Black / Lv.3 / DP 2000 / play 3 / Stnd./Appmon form / Game
//!   attribute / [Offline] type.
//! Digivolve: Black Lv.2: Cost 0.
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0.
//! [Effect]
//!   [Start of Your Main Phase] By trashing 1 card with the [Appmon] trait from your hand,
//!     ＜Draw 1＞ and gain 1 memory.
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Linking] 1 of your opponent's Digimon can't unsuspend until their turn
//!   ends.
//! (ja) 【自分のメインフェイズ開始時】自分の手札から、特徴「アプモン」を持つカード1枚を
//!   破棄することで、≪1ドロー≫、メモリー+1。[リンクDP] DP+2000 [リンク条件] 〈リンク〉特徴
//!   「アプモン」:コスト1 [リンク中効果] 【リンク時】相手のターン終了まで、相手のデジモン1体は
//!   アクティブにならない。
//! Inherited / Security: (none) · Q&A: none published.
//!
//! - Traits: the Appmon FORM words and the Game ATTRIBUTE fold into `traits` (the BT25-004
//!   scope ruling — [Appmon]/[Game] link conditions and digivolve lines must see them); §2-6 has
//!   no Game attribute variant → `Attribute::Absent`, the word carried in `traits`.
//! - effect[0] `When::StartOf(Phase::Main)` (turn-player-only emit — "Your Main Phase"): the
//!   §15-7 by-cost = labeled yes/no gate (offered only with an [Appmon] card in hand) → a
//!   mandatory labeled pick of the card to trash (ANY card type — "1 card with the [Appmon]
//!   trait") → `Op::TrashFromHand` + `Op::Draw{1}` + `Op::GainMemory{+1}`. No printed OPT —
//!   the phase-start timing fires once per turn naturally.
//! - effect[1] `[Link Effect][When Linking]` (`When::WhenLinking` @ `ActiveAt::Link`, resolved
//!   with the HOST as the acting instance): mandatory `Op::Restrict { Unsuspend,
//!   until_their_turn_end }` on 1 opponent Digimon (ST18-11 idiom; no candidate → skipped).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_061::COST_GATE;
use crate::decision::prompt::catalog::bt25_061::LOCK_PICK;
use crate::decision::prompt::catalog::bt25_061::TRASH_PICK;

/// effect[0] `[Start of Your Main Phase]`: by trashing 1 [Appmon] card from the hand, draw 1
/// and gain 1 memory.
const START_OF_MAIN_CYCLE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&COST_GATE),
    payment: CostPlan::One(CostPart::TrashHand {
        accept: |_, d| crate::card_query::catalog::bt25_061::TRAIT_EXACT_1.matches(&d),
        count: CostCardCount::Exact(1),
        auto_single: false,
        prompt: &TRASH_PICK,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        Ok(Outcome::Sequence(vec![
            Op::Draw {
                player: ctx.controller,
                n: 1,
            },
            Op::GainMemory {
                player: ctx.controller,
                delta: 1,
            },
        ]))
    }),
});

/// effect[1] `[Link Effect][When Linking]`: 1 opponent Digimon can't unsuspend until their
/// turn ends (mandatory; no candidate → skipped).
fn when_linking_lock(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LOCK_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::Restrict {
                iid,
                restriction: Restriction::Unsuspend,
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT25-061",
    name: "オフモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(2000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[],
            level: Some(2),
            cost: 0,
            traits: &["アプモン"],
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::OFFLINE],
    attribute: Attribute::Game,
    form: Form::AppStandard,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 1,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] By trashing 1 card with the [Appmon] trait from your hand, ＜Draw 1＞ and gain 1 memory.",
                "【自分のメインフェイズ開始時】自分の手札から、特徴「アプモン」を持つカード1枚を破棄することで、≪1ドロー≫、メモリー+1。",
                "【我方主要階段開始時】從我方手牌中，廢除1張擁有「APP獸」特徵的卡片，《1抽》、記憶體+1。",
                "【我方的主要阶段开始时】可从我方的手牌中，丢弃1张拥有“应用兽”特征的卡牌，并《抽1张卡》，且内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Linking]",
                "【リンク時】",
                "【連線時】",
                "【链接时】",
            )),
            text: PromptText::new(
                "[When Linking] 1 of your opponent's Digimon can't unsuspend until their turn ends.",
                "【リンク時】相手のターン終了まで、相手のデジモン1体はアクティブにならない。",
                "【連線時】在對方回合結束前，對方1隻數碼寶貝無法為活動狀態。",
                "【链接时】直到对方的回合结束为止，对方的1只数码宝贝无法转换为活跃状态。",
            ),
        },
    ],
    effects: &[
        Effect::staged(
            When::StartOf(Phase::Main),
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &START_OF_MAIN_CYCLE_STAGES,
            },
        ),
        Effect::new(
            When::WhenLinking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_linking_lock(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static APP3: CardDef = CardDef {
        number: "T-APP3",
        name: "App3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static PLAIN3: CardDef = CardDef {
        number: "T-PLN3",
        name: "Plain3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FILL: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &APP3, &PLAIN3, &OPP4, &FILL])
    }

    // [Start of Your Main Phase] via a real turn handover: the p1 pass hands the turn to p0
    // (memory snaps to 3, §6-1), the trigger fires at Main start — cost paid, draw + memory.
    #[test]
    fn start_of_main_trashes_appmon_for_draw_and_memory() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -1; // P0-VIEW axis: player 1 is acting
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-061"], false));
        g.players[0].hand = vec!["T-APP3".into(), "T-PLN3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 4];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 6 {
            guard += 1;
            r = match e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone()
            {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { options, .. } => {
                    assert_eq!(
                        options,
                        vec!["T-APP3".to_string()],
                        "only the [Appmon] card"
                    );
                    e.answer_choice(Answer::Indices(vec![0]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.turn, 0);
        assert_eq!(c.memory, 3 + 1, "turn-start 3 (§6-1) + the effect's +1");
        assert_eq!(
            c.players[0].trash,
            vec!["T-APP3".to_string()],
            "the cost trash"
        );
        // hand: 2 start − 1 trashed + 1 turn draw + 1 effect draw = 3.
        assert_eq!(c.players[0].hand.len(), 3);
    }

    // Declining the gate leaves everything untouched (the cost is optional, §15-7-2).
    #[test]
    fn start_of_main_decline_is_a_noop() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = -1;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["BT25-061"], false));
        g.players[0].hand = vec!["T-APP3".into()];
        g.players[0].deck = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Pass);
        if r == StepResult::AwaitDecision {
            assert!(matches!(
                e.decision().expect("d").kind,
                DecisionKind::Optional { .. }
            ));
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 3, "no memory gain");
        assert!(c.players[0].trash.is_empty(), "nothing trashed");
        assert_eq!(c.players[0].hand.len(), 2, "only the turn draw");
    }

    // The ＜Link＞ (cost 1) attaches to an [Appmon] host, adds +2000 link DP, and the
    // [When Linking] lock keeps the opponent's suspended Digimon down through their unsuspend
    // phase.
    #[test]
    fn link_locks_an_opponent_digimon() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 40;
        g.players[0].battle.push(inst(1, &["T-APP3"], false));
        g.players[0].hand = vec!["BT25-061".into()];
        g.players[1].battle.push(inst(10, &["T-OPP4"], true));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Link {
            player: 0,
            source: LinkSource::Hand(0),
            target: 1,
        });
        // The lock pick is mandatory but still pauses (a pick always asks, even with one
        // candidate) — answer it with the lone opponent Digimon.
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 5 {
            guard += 1;
            r = match e.decision().map(|d| d.kind.selection_kind().clone()) {
                Some(DecisionKind::ChooseDigimon { options, .. }) => {
                    assert_eq!(
                        options,
                        vec![10],
                        "the lone opponent Digimon is the pick pool"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                other => panic!("unexpected decision {other:?}"),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.memory, 10 - 1, "the [Link] cost 1 was paid");
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().contains(&"BT25-061".to_string())),
            "the link attached"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            2000 + 2000,
            "the +2000 link DP"
        );
        // Their unsuspend phase must not unsuspend the locked Digimon.
        assert_eq!(e.act(Action::Pass), StepResult::Idle);
        let c = e.committed();
        assert_eq!(c.turn, 1);
        assert!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the locked Digimon stayed suspended through their unsuspend phase"
        );
    }
}
