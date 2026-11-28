//! EX10-014 Weatherdramon（ウェザドラモン） — Digimon / Yellow / Lv.4 / DP 4000 / play 4 / Sup./Appmon /
//!   Navi / [Weather].
//! Digivolve: 黄 Lv.3から2; 全 並から2 (rainbow circle; no color restriction).
//! [Effect]
//!   [Security] At the end of the battle, play this card without paying the cost.
//!   [On Play] [When Digivolving] Give 2 of your opponent's Digimon ＜Security A. -1＞ until their
//!     turn ends.
//! [Link DP] +3000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 2
//! [Link Effect]
//!   [When Attacking] By trashing 1 of this Digimon's link cards, 1 of your opponent's Digimon
//!     gets -6000 DP for the turn.
//! Q&A:
//!   Q5042 — the [Link Effect] cost "1 of this Digimon's link cards" may be paid by trashing THIS
//!     card itself when it's the link card.
//!   Q5043 — with multiple link cards, the cost may be paid with ANOTHER of the host's link cards
//!     (owner picks which → `Op::TrashLinks { picked: true }`).
//!
//! - Typed App form and attribute supply their printed traits.
//! - effect[0] `[Security]` = `When::Security` + `ActiveAt::Security` (the O3 `Op::
//!   PlayThisSecurityCardEndOfBattle` marker, ST8-06/BT3-011 idiom): the security card is played
//!   free after the battle resolves.
//! - effect[1..2] `[On Play]`/`[When Digivolving]`: MANDATORY mass grant of ＜Sec A. -1＞ to min(2,
//!   opponent-Digimon pool) opponent Digimon (§15-10-2-1 do-what-you-can — label only, no gate),
//!   until their turn ends (`until_their_turn_end`).
//! - `[Link Effect] [When Attacking]` = effect[3] `When::WhenAttacking` + `ActiveAt::Link` (the
//!   host is the acting `self_iid`, BT25-093 idiom): the §15-7 "by trashing 1 link" cost is
//!   authored OPTIONAL (labeled yes/no gate, BT25-036 convention) → `Op::TrashLinks { picked }`
//!   cost + `Op::ModifyDp { -6000, ThisTurn }` on a labeled opponent pick.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex10_014::LINK_ATTACK_GATE;
use crate::decision::prompt::catalog::ex10_014::LINK_ATTACK_PICK;
use crate::decision::prompt::catalog::ex10_014::SECA_PICK;

/// `[On Play]`/`[When Digivolving]`: give ＜Security A. -1＞ to (up to) 2 opponent Digimon until
/// their turn ends. Mass pick (§15-10-2-1 do-what-you-can): min(2, pool), label only, no gate.
fn grant_seca_minus1(ctx: &Ctx) -> RunResult {
    let pool = ctx.all_digimons(Filter::opponent_digimon());
    let n = pool.len().min(2) as u8;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    let targets = ctx.pick_digimons_prompt(Filter::opponent_digimon(), n, n, &SECA_PICK)?;
    if targets.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets,
        keyword: Kw::SecurityAttack(-1),
        duration: until_their_turn_end(ctx),
    }]))
}

/// `[Link Effect] [When Attacking]` (host = `self_iid`): the §15-7 optional "by trashing 1 of this
/// Digimon's link cards" cost → 1 opponent Digimon gets -6000 DP for the turn.
static LINK_ATTACK_DEBUFF_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&LINK_ATTACK_GATE),
    payment: CostPlan::One(CostPart::TrashLinks {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        // §15-7-2: the target is chosen only once the cost was actually paid.
        let Some(target) =
            ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LINK_ATTACK_PICK)?
        else {
            return Ok(Outcome::Nothing);
        };
        Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: target,
            delta: -6000,
            duration: Duration::ThisTurn,
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-014",
    name: "ウェザドラモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(3),
            cost: 2,
            ..DigivolveReq::EMPTY
        },
        // Printed rainbow circle: any-color 並, cost 2. Form is a trait.
        DigivolveReq {
            traits: &["並"],
            cost: 2,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WEATHER],
    attribute: Attribute::Navi,
    form: Form::AppSuper,
    link: Some(LinkReq {
        min_level: None,
        traits: &["アプモン"],
        name: None,
        cost: 2,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 3000,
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
                "[On Play] [When Digivolving] Give 2 of your opponent's Digimon ＜Security A. -1＞ until their turn ends.",
                "【登場時】【進化時】相手のターン終了まで、相手のデジモン2体に≪Sアタック-1≫を与える。",
                "【登場時】【進化時】在對方回合結束前，造成對方2隻數碼寶貝《S攻擊-1》。",
                "【登场时】【进化时】直到对方的回合结束为止，给与对方的2只数码宝贝《安防攻击-1》效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[3],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] By trashing 1 of this Digimon's link cards, 1 of your opponent's Digimon gets -6000 DP for the turn.",
                "【アタック時】このデジモンのリンクカード1枚を破棄することで、ターン終了まで、相手のデジモン1体をDP-6000。",
                "【攻擊時】廢除1張此數碼寶貝的連線卡片，在回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【攻击时】可丢弃此数码宝贝的1张链接卡牌，直到回合结束为止，对方1只数码宝贝的DP-6000。",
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
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_seca_minus1(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| grant_seca_minus1(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &LINK_ATTACK_DEBUFF_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A plain Appmon host Weatherdramon can be linked TO / attacks from.
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A yellow Lv.3 source for the printed digivolve line.
    static SRC3: CardDef = CardDef {
        number: "T-SRC3",
        name: "Src3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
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
        assert_eq!(CARD.link_dp, 3000);
        assert!(
            CARD.link
                .as_ref()
                .is_some_and(|l| l.traits == ["アプモン"] && l.cost == 2)
        );
        assert!(
            test_base_traits(&CARD).any(|t| t == "アプモン"),
            "App-fusion / link eligible"
        );
        assert_eq!(
            CARD.digivolve.len(),
            2,
            "includes the printed rainbow form route"
        );
        assert!(
            CARD.digivolve
                .iter()
                .filter(|r| !r.colors.is_empty())
                .all(|r| r.colors == [Color::Yellow] && r.cost == 2)
        );
    }

    // [On Play]: give up to 2 opponent Digimon ＜Security A. -1＞.
    #[test]
    fn on_play_grants_seca_minus1_to_two() {
        let reg = Registry::new(vec![&CARD, &OPP]);
        let mut g = base();
        g.players[0].hand = vec!["EX10-014".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        g.players[1].battle.push(inst(11, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10, 11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(crate::has_keyword(
            c,
            &reg,
            10,
            Property::SecurityAttack(-1)
        ));
        assert!(crate::has_keyword(
            c,
            &reg,
            11,
            Property::SecurityAttack(-1)
        ));
    }

    // box #0 [Security] (O3): the Security Digimon fights first (deleting a ≤4000 attacker), THEN
    // Weatherdramon is played to the defender's field for free.
    #[test]
    fn security_battle_then_play() {
        static SMALL: CardDef = CardDef {
            number: "T-SM",
            name: "Smallmon",
            card_type: CardType::Digimon,
            colors: &[Color::Red],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            play_cost: CardNumber::new(3),
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &SMALL]);
        let mut g = base();
        g.next_iid = 50; // the played Weatherdramon must not reuse the attacker's iid
        g.players[0].battle.push(inst(1, &["T-SM"], &[])); // attacker, 3000 (≤4000)
        g.players[1].security = vec!["EX10-014".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 1),
            "attacker (3000) lost the security-Digimon battle to Weatherdramon (4000)"
        );
        assert!(
            c.players[1]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("EX10-014")),
            "Weatherdramon was then played to p1's field free"
        );
        assert_eq!(c.players[1].security.len(), 0);
    }

    // box #2 [When Digivolving]: give up to 2 opponent Digimon ＜Security A. -1＞, via a real digivolve.
    #[test]
    fn when_digivolving_grants_seca_minus1_to_two() {
        let reg = Registry::new(vec![&CARD, &SRC3, &OPP]);
        let mut g = base();
        g.players[0].battle.push(inst(1, &["T-SRC3"], &[])); // the digivolve source
        g.players[0].hand = vec!["EX10-014".into()];
        g.players[0].deck = vec!["T-SRC3".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        g.players[1].battle.push(inst(11, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10, 11])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(crate::has_keyword(
            c,
            &reg,
            10,
            Property::SecurityAttack(-1)
        ));
        assert!(crate::has_keyword(
            c,
            &reg,
            11,
            Property::SecurityAttack(-1)
        ));
    }

    // [Link Effect] [When Attacking]: while Weatherdramon is a link card on a host, the host's
    // attack lets it trash 1 link and give an opponent Digimon -6000 for the turn.
    #[test]
    fn link_attack_debuffs_opponent_by_6000() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = base();
        // Host carries Weatherdramon as a link card + a plain filler link.
        let mut host = inst(1, &["T-HOST"], &["EX10-014"]);
        host.suspended = false;
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            let d = e.decision().expect("d");
            if d.prompt
                .processing_label
                .as_ref()
                .or(d.prompt.label.as_ref())
                == Some(&LINK_ATTACK_GATE)
            {
                saw_gate = true;
            }
            r = match d.kind.selection_kind().clone() {
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert!(saw_gate, "the link-attack gate was offered");
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "the opponent Digimon lost 6000 DP (7000 -> 1000) for the turn"
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().is_empty()),
            "the link card was trashed as the cost"
        );
    }

    // §15-7-5: with no opponent Digimon to debuff the gate is still offered, and saying yes really
    // trashes the link card — the benefit simply finds nothing.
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
        let reg = Registry::new(vec![&CARD, &HOST, &SEC_TAMER, &OPP]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-014"]));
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
}
