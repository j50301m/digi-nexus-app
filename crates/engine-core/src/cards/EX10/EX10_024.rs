//! EX10-024 Kabemon（カベモン） — Digimon / Black / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / System / [Wallpaper].
//! Digivolve: (no printed colour line — only the SDC).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0.
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//! [Link DP] +2000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1
//! [Link Effect]
//!   [When Attacking] By trashing 1 of this Digimon's link cards, ＜De-Digivolve 1＞ 1 of your
//!     opponent's Digimon.
//! [Inherited] (none)
//! Q&A:
//!   Q5076 — the [Link Effect] cost may be paid by trashing THIS card itself when it's the link card.
//!   Q5077 — with multiple link cards, the cost may be paid with ANOTHER of the host's link cards
//!     (owner picks → `Op::TrashLinks { picked: true }`).
//!
//! - "System" attribute has no §2-6 `Attribute` variant → `Attribute::Absent`, the word carried in `traits`; the "Stnd./Appmon" form
//!   words fold into `traits` (BT23-022/EX10-016 idiom) alongside [Wallpaper]. `"Appmon"` in `traits`
//!   keeps it link / App-fusion eligible AND satisfies its own [Link Condition]-as-material use.
//! - `[Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0` = a colourless Lv.2
//!   [Appmon] `DigivolveReq` (the dump shows NO printed colour line — the SDC is the sole line).
//! - effect[0] `[Security]`: `Op::PlayThisSecurityCardEndOfBattle` (BT23-007 idiom).
//! - `[Link Effect] [When Attacking]` = effect[1] `When::WhenAttacking` + `ActiveAt::Link` (host is the
//!   acting `self_iid`, EX10-016 idiom): the §15-7 "by trashing 1 of this Digimon's link cards" cost is
//!   authored OPTIONAL (labeled yes/no) → `Op::TrashLinks { picked: true }` (Q5077) + `Op::DeDigivolve
//!   { count: 1 }` on 1 opponent Digimon (a labeled pick; the op no-ops on a Digimon with no dv cards,
//!   §16-12).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_024::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex10_024::LINK_ATTACK_GATE;

/// `[Link Effect] [When Attacking]` (host = `self_iid`): optional "by trashing 1 of this Digimon's
/// link cards" cost → ＜De-Digivolve 1＞ 1 opponent Digimon.
static LINK_ATTACK_DEDIGIVOLVE_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&LINK_ATTACK_GATE),
    payment: CostPlan::One(CostPart::TrashLinks {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-7-2: the target is chosen only once the cost was actually paid.
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-024",
    name: "カベモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black],
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    // [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0 (colourless).
    digivolve: &[
        DigivolveReq {
            level: Some(2),
            cost: 0,
            traits: &["アプモン"],
            ..DigivolveReq::EMPTY
        },
        // The printed cost-area line. A source of these colours WITHOUT the
        // special condition's trait qualifies for this and only this.
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WALLPAPER],
    attribute: Attribute::System,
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
            id: "security-play-after-battle",
            registrations: &[0],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] At the end of the battle, play this card without paying the cost.",
                "【セキュリティ】バトル終了時、このカードをコストを支払わずに登場させる。",
                "【安全區】對戰結束時，這張卡片不需耗費消耗值即可登場。",
                "【安防】当战斗结束时，不支付费用登场此卡牌。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[1],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing 1 of this Digimon's link cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "【アタック時】このデジモンのリンクカード1枚を破棄することで、相手のデジモン1体を≪退化1≫。",
                "【攻擊時】廢除1張此數碼寶貝的連線卡片，並將對方1隻數碼寶貝《退化1》。",
                "【攻击时】可丢弃此数码宝贝的1张链接卡牌，并将对方的1只数码宝贝《退化1》。",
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
                run: |_| Ok(Outcome::Sequence(vec![Op::PlayThisSecurityCardEndOfBattle])),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &LINK_ATTACK_DEDIGIVOLVE_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A Lv.4 foe with a Lv.3 under-card so ＜De-Digivolve 1＞ has something to trash.
    static FOE_UNDER: CardDef = CardDef {
        number: "T-FU3",
        name: "FoeUnder3",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static FOE_TOP: CardDef = CardDef {
        number: "T-FT4",
        name: "FoeTop4",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A plain Appmon link card (unconditional ＜Link＞) for the material/attach fixtures.
    static LINK1: CardDef = CardDef {
        number: "T-LINK1",
        name: "Link1mon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        link: Some(LinkReq {
            min_level: None,
            traits: &[],
            name: None,
            cost: 0,
            name_exact: None,
            in_text: None,
        }),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 100;
        g
    }

    #[test]
    fn data_lines() {
        assert_eq!(CARD.link_dp, 2000);
        assert!(
            CARD.link
                .as_ref()
                .is_some_and(|l| l.traits == ["アプモン"] && l.cost == 1)
        );
        assert!(test_base_traits(&CARD).any(|t| t == "アプモン"));
        // BOTH printed lines. The official card prints a cost-area line
        // ("Digivolve Cost 1: Black 0 from Lv.2") AND the [Special Digivolution Condition];
        // this test used to assert the SDC was the only one, which is what let the cost-area
        // line go missing.
        assert_eq!(CARD.digivolve.len(), 2, "both printed lines are carried");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Black] && r.cost == 0 && r.level == Some(2)),
            "the printed cost-area line"
        );
        assert!(CARD.digivolve.iter().any(|r| r.traits == ["アプモン"]
            && r.colors.is_empty()
            && r.cost == 0
            && r.level == Some(2)));
        // [Security] end-of-battle free play present.
        assert!(CARD.effects.iter().any(|e| e.when == When::Security));
    }

    // [Link Effect] [When Attacking]: by trashing the sole link card (Kabemon itself, Q5076),
    // ＜De-Digivolve 1＞ the foe — its top Lv.4 card is trashed, dropping it to Lv.3.
    #[test]
    fn link_attack_dedigivolves_opponent() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE_UNDER, &FOE_TOP]);
        let mut g = base();
        // HOST carries Kabemon as its (only) link card.
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-024"]));
        g.players[1].battle.push(inst(10, &["T-FU3", "T-FT4"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe alive");
        assert_eq!(
            foe.stack().len(),
            1,
            "＜De-Digivolve 1＞ trashed the top card (Lv.4 → Lv.3)"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            host.links().is_empty(),
            "the link card (Kabemon) was trashed as the cost"
        );
    }

    // REVERT-PROOF: declining the yes/no cost leaves the foe untouched and the link card intact.
    #[test]
    fn declining_the_cost_does_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &FOE_UNDER, &FOE_TOP, &LINK1]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-024"]));
        g.players[1].battle.push(inst(10, &["T-FU3", "T-FT4"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)), // decline the cost
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let foe = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("foe alive");
        assert_eq!(
            foe.stack().len(),
            2,
            "no ＜De-Digivolve＞ when the cost is declined"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["EX10-024".to_string()],
            "the link card stayed"
        );
    }

    // §15-7-5: with no opponent Digimon to ＜De-Digivolve＞ the gate is still offered, and saying
    // yes really trashes the link card.
    #[test]
    fn the_link_gate_is_offered_with_no_opponent_digimon() {
        // A Tamer security card: a security check on a Tamer opens no battle, so the attacking
        // host survives and its link count stays readable.
        static SEC_TAMER: CardDef = CardDef {
            number: "T-SECT",
            name: "SecTamer",
            card_type: CardType::Tamer,
            colors: &[Color::Red],
            play_cost: CardNumber::new(2),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &HOST, &SEC_TAMER, &FOE_TOP]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-024"]));
        g.players[1].security = vec!["T-SECT".into(), "T-SECT".into()]; // no opposing Digimon
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            let d = e.decision().expect("d").clone();
            if crate::card_test_choices::has_offered_selection(&e)
                && d.prompt.processing_label.as_ref().or(d
                    .prompt
                    .processing_label
                    .as_ref()
                    .or(d.prompt.label.as_ref()))
                    == Some(&LINK_ATTACK_GATE)
                && d.prompt.intent == PickIntent::MayActivate
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                DecisionKind::YesNo | DecisionKind::Confirm => {
                    if d.prompt
                        .processing_label
                        .as_ref()
                        .or(d.prompt.label.as_ref())
                        == Some(&LINK_ATTACK_GATE)
                        && d.prompt.intent == PickIntent::MayActivate
                    {
                        saw_gate = true;
                    }
                    e.answer_choice(Answer::Bool(true))
                }
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().is_empty()),
            "the cost really was paid — the link card is gone"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // [Security]: a checked Kabemon plays for free at the end of the battle.
    #[test]
    fn security_plays_at_end_of_battle() {
        let reg = Registry::new(vec![&CARD, &HOST]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5; // P0-view axis: p1 acts
        g.next_iid = 100;
        g.players[1].battle.push(inst(1, &["T-HOST"], &[])); // p1 attacker
        g.players[0].security = vec!["EX10-024".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-024")),
            "Kabemon played from security for free at the end of the battle"
        );
    }
}
