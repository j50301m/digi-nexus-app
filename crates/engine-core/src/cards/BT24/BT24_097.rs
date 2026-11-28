//! BT24-097 Soul Fear（ソウルフィアー） — Option / Purple / play cost 5 / [TS] / link card.
//! [Effect]
//!   While you have a [TS] trait Digimon or Tamer on the field, you can ignore this card's color
//!     requirements.
//!   [Security] Activate this card's [Main] effects.
//!   [Main] Delete 1 of your opponent's level 6 or higher Digimon. Then, you may link this card to
//!     1 of your Digimon on the field without paying the cost.
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [TS] trait: Cost 3 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Attacking] [Once Per Turn] Delete 1 of your opponent's level 5 or lower
//!   Digimon.
//! [Inherited] (none)
//! ja: エリアに特徴に「TS」を持つ自分のデジモン/テイマーがいる間、このカードは色条件を無視できる。
//!     【セキュリティ】このカードの【メイン】効果を発揮する。【メイン】Lv.6以上の相手のデジモン1体を
//!     消滅させる。その後、このカードをエリアの自分のデジモン1体にコストを支払わずにリンクできる。
//!     [リンクDP] DP+2000 [リンク条件]〈リンク〉特徴「TS」:コスト3
//!     [リンク中効果]【アタック時】[ターンに1回]Lv.5以下の相手のデジモン1体を消滅させる。
//!
//! Q&A (Q5704–Q5708): identical rulings to BT24-091 (Q5682–Q5686 twin).
//! Q&A: Q5704, Q5708, Q5682, Q5686, Q5705, Q5706, Q5707.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_097::DELETE_PICK;
use crate::decision::prompt::catalog::bt24_097::LINK_ATTACK_PICK;
use crate::decision::prompt::catalog::bt24_097::LINK_TARGET;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt24_097::TRAIT_EXACT_1.matches(card)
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

/// The FIRST clause, shared by `[Main]` and `[Security]`: delete 1 opponent Lv.6+ Digimon.
fn delete_clause(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let mut ops = Vec::new();
    if let Some(t) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon().min_level(6), false, &DELETE_PICK)?
    {
        ops.push(Op::Delete { iid: t });
    }
    Ok(ops)
}

fn main_hand(ctx: &Ctx) -> RunResult {
    let ops = delete_clause(ctx)?;
    if ops.is_empty() {
        self_link(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| self_link(ctx)))
    }
}

/// `[Link Effect] [When Attacking] [OPT]`: on the HOST, delete 1 opponent Lv.5-or-lower Digimon.
fn link_attack_delete(ctx: &Ctx) -> RunResult {
    if let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon().max_level(5),
        false,
        &LINK_ATTACK_PICK,
    )? {
        return Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT24-097",
    name: "ソウルフィアー",
    card_type: CardType::Option,
    colors: &[Color::Purple],
    play_cost: CardNumber::new(5),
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
                "[Main] Delete 1 of your opponent's level 6 or higher Digimon. Then, you may link this card to 1 of your Digimon on the field without paying the cost.",
                "【メイン】Lv.6以上の相手のデジモン1体を消滅させる。その後、このカードをエリアの自分のデジモン1体にコストを支払わずにリンクできる。",
                "【主要】消滅對方1隻Lv.6以上的數碼寶貝。之後，這張卡片不需耗費消耗值即可與我方區域1隻數碼寶貝連線。",
                "【主要】消灭对方1只Lv.6或更高等级的数码宝贝。此后，可以不支付费用将此卡牌与我方区域中的1只数码宝贝链接。",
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
                "[When Attacking] [Once Per Turn] Delete 1 of your opponent's level 5 or lower Digimon.",
                "【アタック時】[ターンに1回]Lv.5以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】［每回合1次］消滅對方1隻Lv.5以下的數碼寶貝。",
                "【攻击时】[每回合1次]消灭对方1只等级不高于Lv.5的数码宝贝。",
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
                run: |ctx| link_attack_delete(ctx),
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
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static OPP6: CardDef = CardDef {
        number: "T-OPP6",
        name: "Bigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Midmon",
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
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &TS3, &OPP6, &OPP4])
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

    // [Main]: the delete pick offers ONLY the opponent's Lv.6 Digimon (never the Lv.4); then the
    // Option self-links to a battle [TS] host.
    #[test]
    fn main_deletes_lv6_and_links() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT24-097".into()];
        g.players[0].battle.push(inst(1, &["T-TS3"])); // purple [TS] host (§4-22 source)
        g.players[1].battle.push(inst(10, &["T-OPP6"])); // Lv.6 — deletable
        g.players[1].battle.push(inst(11, &["T-OPP4"])); // Lv.4 — not a candidate
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        match e.decision().expect("delete pick").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![10], "only the Lv.6 is deletable");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![10])),
            StepResult::AwaitDecision
        ); // delete
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // link gate
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // link target
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.4 survived"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(host.links(), vec!["BT24-097".to_string()], "self-linked");
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT24-097".to_string()),
            "linked → not trashed"
        );
    }

    // M16 (Q5707): with the sole [TS] host in BREEDING, the delete lands on the Lv.6, then the
    // link-target pick offers ONLY the breeding host. Reverting the candidate scan to battle-only
    // leaves no candidate → no link.
    #[test]
    fn self_link_targets_breeding_host() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT24-097".into()];
        g.players[0].breeding.push(inst(3, &["T-TS3"])); // sole [TS] host, in breeding
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "a breeding [TS] Digimon waives the purple colour requirement (Q5704)"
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
        ); // delete pick
        assert!(matches!(
            e.decision().expect("gate").kind,
            DecisionKind::ChooseDigimon { min: 0, .. }
        ));
        match e.decision().expect("link target").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(
                    options,
                    &vec![3],
                    "only the breeding [TS] host qualifies (Q5707)"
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
            vec!["BT24-097".to_string()],
            "the Option linked onto the BREEDING-area Digimon (Q5707)"
        );
    }

    // [Link Effect] [When Attacking]: the linked host, on attack, deletes 1 opponent Lv.5-or-lower
    // Digimon (the Lv.4, never the Lv.6).
    #[test]
    fn link_attack_deletes_lv5_or_lower() {
        let reg = reg();
        let mut g = game();
        let mut host = inst(1, &["T-TS3"]);
        host.links_mut().push("BT24-097".into());
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(10, &["T-OPP4"])); // Lv.4 — the delete target
        g.players[1].battle.push(inst(11, &["T-OPP6"])); // Lv.6 — excluded
        g.players[1].security = vec![SecCard::down("T-OPP4".into())];
        g.players[1].deck = vec!["T-OPP4".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        match e
            .decision()
            .expect("link delete pick")
            .kind
            .selection_kind()
        {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![10], "only the Lv.4 (≤5) is deletable");
            }
            other => panic!("expected ChooseDigimon, got {other:?}"),
        }
        let mut r = e.answer_choice(Answer::Iids(vec![10]));
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.6 stayed"
        );
    }

    // No eligible own host: the security effect deletes without linking.
    #[test]
    fn security_body_only_deletes() {
        let reg = Registry::new(vec![&CARD, &OPP6, &ATTACKER]);
        let mut g = game();
        g.turn = 1;
        g.memory = -3;
        g.players[1].battle.push(inst(1, &["T-ATK"]));
        g.players[1].battle.push(inst(10, &["T-OPP6"]));
        g.players[0].security = vec!["BT24-097".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.6 opponent Digimon was deleted"
        );
        assert!(
            !c.players[0].battle.iter().any(|i| !i.links().is_empty()),
            "no self-link without an eligible own host"
        );
    }
}
