//! BT24-092 Shock Plasma（ショックプラズマ） — Option / Yellow / play cost 3 / [TS] / link card.
//! [Effect]
//!   While you have a [TS] trait Digimon or Tamer on the field, you can ignore this card's color
//!     requirements.
//!   [Security] Activate this card's [Main] effects.
//!   [Main] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, you may link this card
//!     to 1 of your Digimon on the field without paying the cost.
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [TS] trait: Cost 3 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -6000 DP for
//!   the turn.
//! [Inherited] (none)
//! ja: エリアに特徴に「TS」を持つ自分のデジモン/テイマーがいる間、このカードは色条件を無視できる。
//!     【セキュリティ】このカードの【メイン】効果を発揮する。【メイン】ターン終了まで、相手のデジモン
//!     1体をDP-6000。その後、このカードをエリアの自分のデジモン1体にコストを支払わずにリンクできる。
//!     [リンクDP] DP+2000 [リンク条件]〈リンク〉特徴「TS」:コスト3
//!     [リンク中効果]【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-6000。
//!
//! Q&A (Q5687–Q5691): identical rulings to BT24-091 (Q5682–Q5686 twin).
//! Q&A: Q5687, Q5691, Q5682, Q5686, Q5688, Q5689, Q5690.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_092::DP_PICK;

use crate::decision::prompt::catalog::bt24_092::LINK_ATTACK_PICK;
use crate::decision::prompt::catalog::bt24_092::LINK_TARGET;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt24_092::TRAIT_EXACT_1.matches(card)
}

/// The field includes breeding; free linking still requires the printed condition.
fn self_link_candidates(ctx: &Ctx) -> Vec<Iid> {
    let card_id: CardId = CARD.number.to_string();
    ctx.game
        .battle(ctx.controller)
        .chain(ctx.game.breeding(ctx.controller))
        .map(|i| i.iid())
        .filter(|iid| ctx.link_condition_ok(&card_id, ctx.controller, iid))
        .collect()
}

fn self_link(ctx: &Ctx) -> RunResult {
    let cands = self_link_candidates(ctx);
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(cands, 0, 1, &LINK_TARGET)?
        .first()
        .cloned()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::LinkThisCard { target }]))
}

/// The FIRST clause, shared by `[Main]` and `[Security]`: 1 opponent Digimon −6000 DP for turn.
fn debuff_clause(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let mut ops = Vec::new();
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_PICK)? {
        ops.push(Op::ModifyDp {
            iid: t,
            delta: -6000,
            duration: Duration::ThisTurn,
        });
    }
    Ok(ops)
}

fn main_hand(ctx: &Ctx) -> RunResult {
    let ops = debuff_clause(ctx)?;
    if ops.is_empty() {
        self_link(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| self_link(ctx)))
    }
}

/// `[Link Effect] [When Attacking] [OPT]`: on the HOST, 1 opponent Digimon −6000 DP for the turn.
fn link_attack_debuff(ctx: &Ctx) -> RunResult {
    if let Some(t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &LINK_ATTACK_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::ModifyDp {
            iid: t,
            delta: -6000,
            duration: Duration::ThisTurn,
        }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT24-092",
    name: "ショックプラズマ",
    card_type: CardType::Option,
    colors: &[Color::Yellow],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::TS],
    link: Some(LinkReq {
        min_level: None,
        traits: &["TS"],
        name: None,
        cost: 3,
        name_exact: None,
        in_text: None,
    }),
    link_dp: 2000,
    use_requirement: Some(use_requirement),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-main",
            registrations: &[1],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Activate this card's [Main] effects.",
                "【セキュリティ】このカードの【メイン】効果を発揮する。",
                "【安全區】發揮這張卡片的【主要】效果。",
                "【安防】发动此卡牌的【主要】效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] 1 of your opponent's Digimon gets -6000 DP for the turn. Then, you may link this card to 1 of your Digimon on the field without paying the cost.",
                "【メイン】ターン終了まで、相手のデジモン1体をDP-6000。その後、このカードをエリアの自分のデジモン1体にコストを支払わずにリンクできる。",
                "【主要】在回合結束前，對方1隻數碼寶貝的DP值-6000。之後，這張卡片不需耗費消耗值即可與我方區域1隻數碼寶貝連線。",
                "【主要】直到回合结束为止，对方1只数码宝贝的DP-6000。此后，可以不支付费用将此卡牌与我方区域中的1只数码宝贝链接。",
            ),
        },
        EffectText {
            passive: &[],
            id: "link-1",
            registrations: &[2],
            section: EffectSection::Link,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon gets -6000 DP for the turn.",
                "【アタック時】[ターンに1回]ターン終了まで、相手のデジモン1体をDP-6000。",
                "【攻擊時】［每回合1次］在回合結束前，對方1隻數碼寶貝的DP值-6000。",
                "【攻击时】[每回合1次]直到回合结束为止，对方1只数码宝贝的DP-6000。",
            ),
        },
    ],
    effects: &[
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_hand(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| main_hand(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| link_attack_debuff(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static TS3: CardDef = CardDef {
        number: "T-TS3",
        name: "Tsmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    static WEAK: CardDef = CardDef {
        number: "T-WEAK",
        name: "Weakmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        ..CardDef::EMPTY
    };
    static ATTACKER: CardDef = CardDef {
        number: "T-ATK",
        name: "Attackmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &TS3, &OPP, &WEAK])
    }

    fn game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 60;
        g
    }

    // [Main]: −6000 DP on a 5000-DP opponent brings it below 0 → the §17 rule check deletes it;
    // then the Option self-links to a battle [TS] host.
    #[test]
    fn main_debuff_deletes_and_links() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT24-092".into()];
        g.players[0].battle.push(inst(1, &["T-TS3"])); // yellow [TS] host (§4-22 source)
        g.players[1].battle.push(inst(10, &["T-WEAK"])); // 5000 → −6000 = deleted
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // DP target
        assert_eq!(crate::effective_dp(e.game(), &reg, 10), 0);
        assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // link gate
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // link target
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "5000 − 6000 ⇒ deleted (§17)"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["BT24-092".to_string()],
            "the Option self-linked"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT24-092".to_string()),
            "linked → not trashed"
        );
    }

    // M16 (Q5690): with the sole [TS] host in BREEDING, the −6000 lands on the opponent, then the
    // link-target pick offers ONLY the breeding host. Reverting the candidate scan to battle-only
    // leaves no candidate → no link.
    #[test]
    fn self_link_targets_breeding_host() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT24-092".into()];
        g.players[0].breeding.push(inst(3, &["T-TS3"])); // sole [TS] host, in breeding
        g.players[1].battle.push(inst(10, &["T-OPP"]));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "a breeding [TS] Digimon waives the yellow colour requirement (Q5687)"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // DP target
        assert!(matches!(
            e.decision().expect("gate").kind,
            DecisionKind::ChooseDigimon { min: 0, .. }
        ));
        // link gate
        match e.decision().expect("link target").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(
                    options,
                    &vec![3],
                    "only the breeding [TS] host qualifies (Q5690)"
                );
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(e.answer_choice(Answer::Iids(vec![3])), StepResult::Idle);
        let c = e.committed();
        let breeder = c.players[0]
            .breeding
            .iter()
            .find(|i| i.iid == 3)
            .expect("breeding host");
        assert_eq!(
            breeder.links(),
            vec!["BT24-092".to_string()],
            "the Option linked onto the BREEDING-area Digimon (Q5690)"
        );
    }

    // [Link Effect] [When Attacking]: the linked host, on attack, gives an opponent Digimon −6000.
    #[test]
    fn link_attack_debuffs() {
        let reg = reg();
        let mut g = game();
        let mut host = inst(1, &["T-TS3"]);
        host.links_mut().push("BT24-092".into());
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(10, &["T-OPP"])); // 7000 — survives −6000 (1000 left)
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        g.players[1].deck = vec!["T-OPP".into(); 3];
        let mut e = Engine::new(g, &reg);
        // The [Link Effect][When Attacking] raises the −6000 target pick; the attack then resolves
        // against the 1 security card. Drain every prompt: the debuff pick → opp Digimon 10, else no.
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                other => panic!("unexpected decision: {other:?}"),
            };
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 10),
            1000,
            "7000 − 6000 = 1000 (the link debuff applied)"
        );
    }

    // No eligible own host: the security effect debuffs without linking.
    #[test]
    fn security_debuff_then_link_accept_decline_and_breeding() {
        for (zone, accept) in [(0, false), (1, false), (1, true), (2, true)] {
            let reg = Registry::new(vec![&CARD, &OPP, &ATTACKER, &TS3]);
            let mut g = game();
            g.turn = 1;
            g.memory = -3;
            g.players[1].battle.push(inst(1, &["T-ATK"]));
            g.players[0].security = vec!["BT24-092".into()];
            if zone == 1 {
                g.players[0].battle.push(inst(10, &["T-TS3"]));
            }
            if zone == 2 {
                g.players[0].breeding.push(inst(10, &["T-TS3"]));
            }
            let mut e = Engine::new(g, &reg);
            let mut r = e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            });
            let mut link_offered = false;
            for _ in 0..15 {
                if r != StepResult::AwaitDecision {
                    break;
                }
                r = match e.decision().unwrap().kind.selection_kind().clone() {
                    DecisionKind::ChooseDigimon { min: 0, .. } => {
                        assert_eq!(
                            e.decision().unwrap().prompt.label.as_ref(),
                            Some(LINK_TARGET.text())
                        );
                        link_offered = true;
                        assert_eq!(crate::effective_dp(e.game(), &reg, 1), 2000);
                        assert!(
                            !e.game().players[0]
                                .trash
                                .iter()
                                .any(|card| card.number() == &"BT24-092".to_string())
                        );
                        e = Engine::restore(e.snapshot(), &reg);
                        e.answer_choice(Answer::Iids(if accept { vec![10] } else { vec![] }))
                    }
                    DecisionKind::ChooseDigimon { options, .. } => {
                        e.answer_choice(Answer::Iids(vec![options[0]]))
                    }
                    other => panic!("unexpected decision {other:?}"),
                };
            }
            assert_eq!(r, StepResult::Idle);
            assert_eq!(link_offered, zone != 0);
            let c = e.committed();
            assert_eq!(crate::effective_dp(c, &reg, 1), 2000);
            assert!(c.players[0].security.is_empty());
            assert_eq!(
                c.players[0]
                    .trash
                    .iter()
                    .any(|card| card.number() == &"BT24-092".to_string()),
                !accept
            );
            let linked: Vec<_> = c.players[0]
                .battle
                .iter()
                .chain(c.players[0].breeding.iter())
                .flat_map(|i| i.links())
                .collect();
            assert_eq!(linked.len(), usize::from(accept));
            if accept {
                assert_eq!(linked[0], "BT24-092");
            }
        }
    }
}
