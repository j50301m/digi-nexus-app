//! EX10-062 Yujin Ozora（大空勇仁） — Tamer / Black / play cost 3 / [App Driver]·[Appmon]·[Leviathan].
//! Number: EX10-062 · Name: Yujin Ozora · Card Type: Tamer · Colour: Black · Cost: 3 ·
//!   Traits: [App Driver], [Appmon], [Leviathan].
//! [Effect]
//!   [Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.
//!   [All Turns] When effects trash any of your Digimon's link cards, by suspending this Tamer,
//!     ＜Draw 1＞.
//!   [End of Your Turn] [Once Per Turn] 1 of your Digimon may app fuse into a Digimon card in the hand.
//! [Inherited] (none)
//! [Security] [Security] Play this card without paying the cost.
//!
//! References: Q5172, §15-7.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_062::FUSE_GATE;
use crate::decision::prompt::catalog::ex10_062::FUSE_PICK;
use crate::decision::prompt::catalog::ex10_062::SUSPEND_GATE;

/// The legal effect-driven App Fusion triples `(hand_index, target, link_from, fusion card)` for the
/// controller, validated by the shared `ctx.app_fusion_match` (Some ⇒ legal). Only hand cards that
/// declare App-Fusion requirements are scanned; every ordered pair of the controller's battle Digimon
/// is a candidate (target = the Digimon the fusion card stacks onto, link_from = the one carrying the
/// link card — often the same Digimon). (The BT21-084 Haru idiom.)
fn app_fusion_candidates(ctx: &Ctx) -> Vec<(usize, Iid, Iid, CardId)> {
    let p = ctx.controller;
    let my_iids: Vec<Iid> = ctx.game.battle(p).map(|i| i.iid()).collect();
    let mut out: Vec<(usize, Iid, Iid, CardId)> = Vec::new();
    for (hi, card) in ctx.game.own_hand().iter().enumerate() {
        let is_fusion = ctx.registry.get(card).is_some_and(|d| d.has_app_fusion());
        if !is_fusion {
            continue;
        }
        for target in &my_iids {
            for link_from in &my_iids {
                if ctx.app_fusion_match(p, hi, target, link_from).is_some() {
                    out.push((hi, target.clone(), link_from.clone(), card.clone()));
                }
            }
        }
    }
    out
}

/// effect[0] `[Start of Your Main Phase]`: if the opponent has a Digimon, gain 1 memory.
fn start_of_main(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    if !controls_field_digimon(ctx.game, ctx.registry, opp, |d| d.is_digimon()) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GainMemory {
        player: ctx.controller,
        delta: 1,
    }]))
}

/// effect[1] NEW-1 `[All Turns]` board observer (`When::AnyLinkCardsTrashed`): when effects trash any
/// of your Digimon's link cards, by suspending this Tamer, ＜Draw 1＞.
const ON_LINK_CARDS_TRASHED_STAGES: EffectStage = EffectStage::If {
    condition: |ctx, _| {
        // Board observer: the owner-scoped sweep only reaches this Tamer when a link on the controller's
        // OWN board was trashed, so no host gate is needed.
        if !matches!(ctx.event.clone(), Event::LinkCardsTrashed { .. }) {
            return false;
        }
        let Some(me) = ctx.self_iid.clone() else {
            return false;
        };
        // §15-7 "by suspending this Tamer" (optional; fail-closed if already suspended / can't suspend).
        if is_suspended(ctx.game, &me) || ctx.restricted(&me, Restriction::Suspend) || false {
            return false;
        }
        true
    },
    then: &EffectStage::By(CostClause {
        clause: CostClauseId::By(0),
        offer: CostOffer::Optional(&SUSPEND_GATE),
        payment: CostPlan::One(CostPart::SuspendSelf),
        benefit: &EffectStage::Process(|ctx, _| {
            Ok(Outcome::Sequence(vec![Op::Draw {
                player: ctx.controller,
                n: 1,
            }]))
        }),
    }),
};

/// effect[2] `[End of Your Turn][OPT]`: 1 of your Digimon may app fuse into a Digimon card in the hand.
fn end_of_turn_app_fuse(ctx: &ActivationCtx) -> RunResult {
    if ctx.game.turn() != ctx.controller {
        return Ok(Outcome::Nothing); // [End of Your Turn]
    }
    let p = ctx.controller;
    let cands = app_fusion_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    ctx.activate_selection(&FUSE_GATE, |ctx| {
        let opts: Vec<CardId> = cands.iter().map(|(_, _, _, c)| c.clone()).collect();
        let Some(&pos) = ctx.pick_from_cards_prompt(opts, 1, 1, &FUSE_PICK)?.first() else {
            return Ok(Outcome::Nothing);
        };
        let Some(&(hand_index, ref target, ref link_from, _)) = cands.get(pos) else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::AppFusionByEffect {
            player: p,
            target: target.clone(),
            source: AppFuseSource::Hand(hand_index),
            link_from: link_from.clone(),
        }]))
    })
    .map(|selected| selected.unwrap_or(Outcome::Nothing))
}

pub static CARD: CardDef = CardDef {
    number: "EX10-062",
    name: "大空勇仁",
    card_type: CardType::Tamer,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[
        crate::TypeTrait::APP_DRIVER,
        crate::TypeTrait::APPMON,
        crate::TypeTrait::LEVIATHAN,
    ],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-play",
            registrations: &[3],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Play this card without paying the cost.",
                "【セキュリティ】このカードをコストを支払わずに登場させる。",
                "【安全區】不需耗費消耗值即可登場。",
                "【安防】不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Start of Your Main Phase]",
                "【自分のメインフェイズ開始時】",
                "【我方主要階段開始時】",
                "【我方的主要阶段开始时】",
            )),
            text: PromptText::new(
                "[Start of Your Main Phase] If your opponent has a Digimon, gain 1 memory.",
                "【自分のメインフェイズ開始時】相手のデジモンがいるなら、メモリー+1。",
                "【我方主要階段開始時】若場上存在對方數碼寶貝，記憶體+1。",
                "【我方的主要阶段开始时】若对方的场上存在数码宝贝，则内存值+1。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-3",
            registrations: &[2],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[End of Your Turn] [Once Per Turn]",
                "【自分のターン終了時】[ターンに1回]",
                "【我方回合結束時】［每回合1次］",
                "【我方的回合结束时】[每回合1次]",
            )),
            text: PromptText::new(
                "[End of Your Turn] [Once Per Turn] 1 of your Digimon may app fuse into a Digimon card in the hand.",
                "【自分のターン終了時】[ターンに1回]自分のデジモン1体を手札のデジモンカードにアプ合体できる。",
                "【我方回合結束時】［每回合1次］我方1隻數碼寶貝可以APP合體手牌中的數碼寶貝卡。",
                "【我方的回合结束时】[每回合1次]可以将我方的1只数码宝贝应用合体成手牌中的数码宝贝卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[All Turns]",
                "【お互いのターン】",
                "【雙方回合】",
                "【双方的回合】",
            )),
            text: PromptText::new(
                "[All Turns] When effects trash any of your Digimon's link cards, by suspending this Tamer, ＜Draw 1＞.",
                "【お互いのターン】自分のデジモンのリンクカードが効果で破棄されたとき、このテイマーをレストさせることで、≪1ドロー≫。",
                "【雙方回合】我方數碼寶貝的連線卡片因效果而被廢除時，使此馴獸師休息，《1抽》。",
                "【双方的回合】当我方数码宝贝的链接卡牌因效果被丢弃时，可将此驯兽师转换为休息状态，并《抽1张卡》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::StartOf(Phase::Main),
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| start_of_main(ctx),
            },
        ),
        Effect::staged(
            When::AnyLinkCardsTrashed,
            StagedEffectBox {
                turn: TurnScope::Always,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                stages: &ON_LINK_CARDS_TRASHED_STAGES,
            },
        ),
        Effect::new(
            When::EndOfTurn,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| end_of_turn_app_fuse(ctx),
            },
        ),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCard])),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Appmon link card.
    static LINK: CardDef = CardDef {
        number: "T-LINK",
        name: "Linkmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A p0 Tamer whose [Main] trashes link-card index 0 off battle iid 1 (drives an effect trash).
    static LINK_TRASHER: CardDef = CardDef {
        number: "T-LTRASH",
        name: "LinkTrashermon",
        card_type: CardType::Tamer,
        colors: &[Color::Black],
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::Main,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![
                        crate::OpData::TrashLinkAt {
                            iid: ctx.game.test_reference(1),
                            index: 0,
                        },
                    ]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn on_field(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.number, "EX10-062");
        assert_eq!(CARD.card_type, CardType::Tamer);
        assert_eq!(CARD.play_cost, 3);
        assert!(test_base_traits(&CARD).any(|t| t == "アプモン"));
        assert!(test_base_traits(&CARD).any(|t| t == "リヴァイアサン"));
        assert_eq!(CARD.effects.len(), 4);
        // The [Security] free-play box.
        assert!(
            CARD.effects
                .iter()
                .any(|e| matches!(e.when, When::Security))
        );
    }

    // Trashing your Digimon's link by effect suspends Yujin and draws one.
    #[test]
    fn new1_link_trash_suspends_yujin_and_draws() {
        let reg = Registry::new(vec![&CARD, &HOST, &LINK, &LINK_TRASHER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 0;
        g.next_iid = 100;
        // Host carrying a link card; Yujin as the board observer; a trasher.
        let mut host = on_field(1, &["T-HOST"]);
        *host.links_mut() = vec!["T-LINK".into()];
        g.players[0].battle.push(host);
        g.players[0].battle.push(on_field(2, &["T-LTRASH"]));
        g.players[0].battle.push(on_field(3, &["EX10-062"])); // Yujin
        g.players[0].deck = vec!["T-OPP".into(); 3]; // ＜Draw 1＞ source
        // An OPPONENT copy of Yujin must NOT fire (owner-scoped sweep).
        g.players[1].battle.push(on_field(10, &["EX10-062"]));
        let mut e = Engine::new(g, &reg);
        // Pay the suspend cost when prompted; decline anything else.
        let mut r = e.act(Action::ActivateMain { iid: 2 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(host.links().is_empty(), "the link card was trashed");
        let yujin = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 3)
            .expect("yujin");
        assert!(yujin.suspended, "Yujin suspended as the cost");
        assert_eq!(c.players[0].hand.len(), 1, "＜Draw 1＞ resolved");
        // The opponent's Yujin copy never suspended (owner-scoped).
        assert!(
            !c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 10)
                .is_some_and(|i| i.suspended),
            "the opponent's copy did not fire"
        );
    }

    // [Start of Your Main Phase]: opponent has a Digimon → +1 memory (engine-driven via AdvancePhase
    // Breeding→Main; EX7-063 idiom). Revert-proof for the opponent-Digimon condition.
    #[test]
    fn start_main_gains_memory_when_opponent_has_digimon() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding; // advancing one phase lands on Main → fires the trigger
        g.turn_count = 2;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX10-062"]));
        g.players[1].battle.push(on_field(5, &["T-OPP"])); // opponent Digimon present
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(
            e.committed().memory,
            2,
            "gained 1 memory (opponent has a Digimon)"
        );
    }

    // [Start of Your Main Phase]: opponent has NO Digimon → no gain (revert-proof for the condition).
    #[test]
    fn start_main_no_gain_without_opponent_digimon() {
        let reg = Registry::new(vec![&CARD]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Breeding;
        g.turn_count = 2;
        g.memory = 1;
        g.next_iid = 100;
        g.players[0].battle.push(on_field(1, &["EX10-062"]));
        let mut e = Engine::new(g, &reg);
        assert_eq!(e.act(Action::AdvancePhase), StepResult::Idle);
        assert_eq!(e.committed().memory, 1, "no opponent Digimon → no gain");
    }

    // box #2 [End of Your Turn][OPT] (real drive): ending your turn app-fuses one of your Digimon
    // into a hand Digimon card whose [App Fusion] line the board satisfies.
    #[test]
    fn end_of_turn_real_app_fuses_into_a_hand_card() {
        // An [App Fusion] card: fuses onto "Hostmon" while it carries the link card "Linkmon".
        static APPFUSE: CardDef = CardDef {
            number: "T-AF",
            name: "AppFusemon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(5),
            dp: CardNumber::new(7000),
            play_cost: CardNumber::new(7),
            app_fusion: &[AppFusionReq {
                link_card: "Linkmon", // matched by NAME (name_is), not card number
                from_name: "Hostmon",
                cost: 1,
            }],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &LINK, &APPFUSE, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main; // advancing out of Main ends your turn
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 30;
        g.players[0].battle.push(on_field(1, &["EX10-062"])); // Yujin
        let mut host = on_field(2, &["T-HOST"]);
        *host.links_mut() = vec!["T-LINK".into()]; // the [App Fusion] material
        g.players[0].battle.push(host);
        g.players[0].hand = vec!["T-AF".into()];
        g.players[0].deck = vec!["T-OPP".into(); 3];
        g.players[1].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::AdvancePhase);
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        let fused = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("the fused host");
        assert_eq!(
            fused.stack_top().map(String::as_str),
            Some("T-AF"),
            "the hand [App Fusion] card became the new top, got {:?}",
            fused.stack()
        );
        assert!(
            fused.stack().contains(&"T-LINK".to_string()),
            "§8-4: the consumed link card is stacked as a digivolution card, got {:?}",
            fused.stack()
        );
        assert!(
            c.players[0].hand.iter().all(|x| x != "T-AF"),
            "it left the hand"
        );
    }

    // [Security]: a checked Tamer is played to the field for free.
    #[test]
    fn security_plays_the_tamer_free() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 100;
        g.players[1].battle.push(on_field(1, &["T-OPP"])); // attacker
        g.players[0].security = vec!["EX10-062".into()];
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
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-062")),
            "the Tamer played from security for free"
        );
    }
}
