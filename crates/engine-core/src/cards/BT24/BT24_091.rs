//! BT24-091 Tidal Stream（タイダルストリーム） — Option / Blue / play cost 5 / [TS] / link card.
//! [Effect]
//!   While you have a [TS] trait Digimon or Tamer on the field, you can ignore this card's color
//!     requirements.
//!   [Security] Activate this card's [Main] effects.
//!   [Main] Return all of your opponent's lowest level Digimon to the hand. If this effect
//!     returned, 1 of your [TS] trait Digimon unsuspends. Then, you may link this card to 1 of
//!     your Digimon on the field without paying the cost.
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [TS] trait: Cost 3 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] [When Attacking] [Once Per Turn] Return 1 of your opponent's lowest level
//!   Digimon to the hand.
//! [Inherited] (none)
//! ja: エリアに特徴に「TS」を持つ自分のデジモン/テイマーがいる間、このカードは色条件を無視できる。
//!     【セキュリティ】このカードの【メイン】効果を発揮する。【メイン】最もLv.の低い相手のデジモン
//!     全てを手札に戻す。この効果で戻したなら、特徴に「TS」を持つ自分のデジモン1体をアクティブに
//!     する。その後、このカードをエリアの自分のデジモン1体にコストを支払わずにリンクできる。
//!     [リンクDP] DP+2000 [リンク条件]〈リンク〉特徴「TS」:コスト3
//!     [リンク中効果]【アタック時】[ターンに1回]最もLv.の低い相手のデジモン1体を手札に戻す。
//!
//! Q&A (Q5682–Q5686):
//! Q&A: Q5682, Q5686, Q5683, Q5684, Q5685.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt24_091::LINK_ATTACK_PICK;
use crate::decision::prompt::catalog::bt24_091::LINK_TARGET;
use crate::decision::prompt::catalog::bt24_091::UNSUSPEND_PICK;

fn use_requirement(card: &FieldCard<'_>) -> bool {
    crate::card_query::catalog::bt24_091::TRAIT_EXACT_1.matches(card)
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

/// The opponent's lowest-level field Digimon (dynamic min over printed level; a level-less
/// instance is excluded). Empty ⇒ nothing to return.
fn opponent_lowest_level(ctx: &Ctx) -> Vec<Iid> {
    let with_levels: Vec<(Iid, CardNumber<u8>)> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .map(|iid| {
            (
                iid.clone(),
                top_card_def(ctx.game, ctx.registry, iid)
                    .map_or(CardNumber::ABSENT, |d| d.effective_level()),
            )
        })
        .collect();
    let min = CardNumber::lowest(with_levels.iter().map(|(_, l)| *l));
    if !min.exists() {
        return Vec::new();
    };
    with_levels
        .into_iter()
        .filter(|(_, l)| *l == min)
        .map(|(iid, _)| iid)
        .collect()
}

fn unsuspend_after_return(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(
        Filter::your_digimon().with_trait(&crate::card_query::catalog::bt24_091::TRAIT_EXACT_1),
    );
    let Some(iid) = ctx
        .pick_from_iids_prompt(cands, 1, 1, &UNSUSPEND_PICK)?
        .first()
        .cloned()
    else {
        return self_link(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::Unsuspend { iid }],
        |ctx, _| self_link(ctx),
    ))
}

fn main_hand(ctx: &Ctx) -> RunResult {
    let ops = Simultaneous::ReturnToHand {
        targets: opponent_lowest_level(ctx),
    }
    .into_ops();
    if ops.is_empty() {
        return self_link(ctx);
    }
    Ok(Outcome::then_sequence(ops, move |ctx, applied| {
        if applied.count(0) > 0 {
            unsuspend_after_return(ctx)
        } else {
            self_link(ctx)
        }
    }))
}

/// `[Link Effect] [When Attacking] [OPT]`: on the HOST, return 1 opponent lowest-level Digimon.
fn link_attack_return(ctx: &Ctx) -> RunResult {
    let lowest = opponent_lowest_level(ctx);
    if let Some(t) = ctx
        .pick_from_iids_prompt(lowest, 1, 1, &LINK_ATTACK_PICK)?
        .first()
        .cloned()
    {
        return Ok(Outcome::Sequence(vec![Op::ReturnToHand { iid: t }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "BT24-091",
    name: "タイダルストリーム",
    card_type: CardType::Option,
    colors: &[Color::Blue],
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
                "[Main] Return all of your opponent's lowest level Digimon to the hand. If this effect returned, 1 of your [TS] trait Digimon unsuspends. Then, you may link this card to 1 of your Digimon on the field without paying the cost.",
                "【メイン】最もLv.の低い相手のデジモン全てを手札に戻す。この効果で戻したなら、特徴に「TS」を持つ自分のデジモン1体をアクティブにする。その後、このカードをエリアの自分のデジモン1体にコストを支払わずにリンクできる。",
                "【主要】將對方Lv.最低的數碼寶貝全數放回手牌。若以此效果放回卡組，將我方1隻擁有「TS」特徵的數碼寶貝置為活動狀態。之後，這張卡片不需耗費消耗值即可與我方區域1隻數碼寶貝連線。",
                "【主要】将对方所有Lv.数值最低的数码宝贝放回到其手牌中。若通过此效果放回卡牌，则将我方1只拥有“TS”特征的数码宝贝转换为活跃状态。此后，可以不支付费用将此卡牌与我方区域中的1只数码宝贝链接。",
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
                "[When Attacking] [Once Per Turn] Return 1 of your opponent's lowest level Digimon to the hand.",
                "【アタック時】[ターンに1回]最もLv.の低い相手のデジモン1体を手札に戻す。",
                "【攻擊時】［每回合1次］將對方1隻Lv.最低的數碼寶貝放回手牌。",
                "【攻击时】[每回合1次]将对方1只Lv.数值最低的数码宝贝放回到其手牌中。",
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
                run: |ctx| link_attack_return(ctx),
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
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Lowmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Highmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        ..CardDef::EMPTY
    };
    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &TS3, &OPP3, &OPP5])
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

    // [Main] full chain: mass-bounce the opponent's lowest-level Digimon (only the Lv.3, never the
    // Lv.5), unsuspend 1 of your suspended [TS] Digimon, then self-link the Option to a battle host.
    #[test]
    fn main_bounce_unsuspend_and_link() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT24-091".into()];
        let mut host = inst(1, &["T-TS3"]); // battle [TS] host, blue (§4-22 source)
        host.suspended = true; // the unsuspend target AND a legal link host
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(10, &["T-OPP3"])); // Lv.3 — bounced
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // Lv.5 — survives
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 10));
        assert_eq!(
            e.answer_choice(Answer::Iids(vec![1])),
            StepResult::AwaitDecision
        ); // unsuspend pick
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        ); // link gate
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle); // link target
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "Lv.3 bounced"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "Lv.5 survived"
        );
        assert!(c.players[0].hand.is_empty() || !c.players[0].hand.iter().any(|x| x == "BT24-091"));
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(!host.suspended, "the [TS] host unsuspended");
        assert_eq!(
            host.links(),
            vec!["BT24-091".to_string()],
            "the Option self-linked"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT24-091".to_string()),
            "the linked card isn't trashed"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 1),
            4000 + 2000,
            "[Link DP] +2000 live"
        );
    }

    #[test]
    fn only_an_actual_return_enables_unsuspend_but_link_is_independent() {
        static PROTECTED: CardDef = CardDef {
            number: "T-PROTECTED-091",
            persistent: &[Persistent {
                active_at: ActiveAt::Top,
                scope: Scope::This,
                turn: TurnScope::Always,
                apply: PersistentApply::DpAndKeyword(|_| {
                    vec![Modifier::Immune(Immunity::ReturnByEffects)]
                }),
            }],
            name: "Protectedmon",
            card_type: CardType::Digimon,
            colors: &[Color::Black],
            level: CardNumber::new(3),
            dp: CardNumber::new(3000),
            ..CardDef::EMPTY
        };
        for has_returnable in [false, true] {
            let reg = Registry::new(vec![&CARD, &TS3, &OPP3, &PROTECTED]);
            let mut g = game();
            g.players[0].hand = vec!["BT24-091".into()];
            let mut host = inst(1, &["T-TS3"]);
            host.suspended = true;
            g.players[0].battle.push(host);
            g.players[1].battle.push(inst(10, &["T-PROTECTED-091"]));
            if has_returnable {
                g.players[1].battle.push(inst(11, &["T-OPP3"]));
            }
            let mut e = Engine::new(g, &reg);
            assert_eq!(
                e.act(Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
                StepResult::AwaitDecision
            );
            assert!(e.game().players[1].battle.iter().any(|i| i.iid == 10));
            assert!(!e.game().players[1].battle.iter().any(|i| i.iid == 11));
            if has_returnable {
                assert!(matches!(
                    e.decision().unwrap().kind,
                    DecisionKind::ChooseDigimon { .. }
                ));
                assert_eq!(
                    e.answer_choice(Answer::Iids(vec![1])),
                    StepResult::AwaitDecision
                );
            }
            assert!(matches!(
                e.decision().unwrap().kind,
                DecisionKind::ChooseDigimon { min: 0, .. }
            ));
            assert_eq!(e.game().players[0].battle[0].suspended, !has_returnable);
            e = Engine::restore(e.snapshot(), &reg);

            assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
            assert_eq!(
                e.committed().players[0].battle[0].links(),
                vec!["BT24-091".to_string()]
            );
            assert_eq!(
                e.committed().players[0].battle[0].suspended,
                !has_returnable
            );
            assert!(
                !e.committed().players[0]
                    .trash
                    .iter()
                    .any(|c| c == "BT24-091")
            );
        }
    }

    // M16 (Q5685): the self-link MAY target a BREEDING-area Digimon. With the ONLY [TS] host in
    // breeding (none in battle), the colour requirement is still waived (Q5682 breeding counts),
    // the "if returned" unsuspend auto-resolves (no suspended battle [TS]), and the link-target
    // pick offers ONLY the breeding host — the card attaches there. Reverting
    // `self_link_candidates` to `pl.battle` only leaves no candidate → no link (regression proof).
    #[test]
    fn self_link_targets_breeding_host() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT24-091".into()];
        // A Lv.3 [TS] Digimon in breeding (a hatched Rookie awaiting a move) — the sole [TS] host.
        g.players[0].breeding.push(inst(3, &["T-TS3"]));
        g.players[1].battle.push(inst(10, &["T-OPP3"])); // Lv.3 to bounce (so `returned` = true)
        // §4-22: a breeding [TS] Digimon waives the blue colour requirement (Q5682).
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::UseOption {
                    player: 0,
                    hand_idx: 0
                }),
            "a breeding [TS] Digimon waives the blue colour requirement (Q5682)"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0
            }),
            StepResult::AwaitDecision
        );
        // First decision = the link gate (bounce is mass/no-pick; the unsuspend auto-resolved
        // empty). Answer yes.
        assert!(matches!(
            e.decision().expect("link gate").kind,
            DecisionKind::ChooseDigimon { min: 0, .. }
        ));

        // The link-target pick offers ONLY the breeding host (iid 3).
        match e.decision().expect("link target").kind.selection_kind() {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(
                    options,
                    &vec![3],
                    "only the breeding [TS] host qualifies (Q5685)"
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
            vec!["BT24-091".to_string()],
            "the Option linked onto the BREEDING-area Digimon (Q5685)"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT24-091".to_string()),
            "linked → not trashed"
        );
    }

    // [Link Effect] [When Attacking]: the linked host, on attack, returns 1 of the opponent's
    // lowest-level Digimon.
    #[test]
    fn link_attack_returns_lowest_level() {
        let reg = reg();
        let mut g = game();
        let mut host = inst(1, &["T-TS3"]);
        host.links_mut().push("BT24-091".into());
        g.players[0].battle.push(host);
        g.players[1].battle.push(inst(10, &["T-OPP3"])); // Lv.3 — the return target
        g.players[1].battle.push(inst(11, &["T-OPP5"])); // Lv.5
        g.players[1].security = vec![SecCard::down("T-OPP3".into())];
        g.players[1].deck = vec!["T-OPP3".into(); 3];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player
            }),
            StepResult::AwaitDecision
        );
        // The [When Attacking] link OPT offers the lowest-level opponent Digimon (the Lv.3 only).
        match e
            .decision()
            .expect("link attack pick")
            .kind
            .selection_kind()
        {
            DecisionKind::ChooseDigimon { options, .. } => {
                assert_eq!(options, &vec![10], "only the Lv.3 (lowest) is returnable");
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
            "the Lv.3 was returned to hand"
        );
    }

    // No eligible own host: the checked card returns the lowest-level enemy, then goes to trash.
    #[test]
    fn security_bounces_lowest_and_is_not_linked() {
        let reg = reg();
        let mut g = game();
        g.turn = 0;
        // Player 0 attacks with a Lv.5; a separate Lv.3 (lowest) is the bounce target.
        g.players[0].battle.push(inst(1, &["T-OPP5"])); // the attacker (Lv.5)
        g.players[0].battle.push(inst(2, &["T-OPP3"])); // Lv.3 — the lowest-level bounce target
        g.players[1].security = vec![SecCard::down("BT24-091".into())];
        g.players[1].deck = vec!["T-OPP3".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 12 {
            guard += 1;
            assert!(
                !matches!(
                    e.decision().map(|d| d.kind.selection_kind().clone()),
                    Some(DecisionKind::YesNo)
                ),
                "no link gate without an eligible own host"
            );
            r = e.answer_choice(Answer::Bool(false));
        }
        let c = e.committed();
        assert!(
            !c.players[0].battle.iter().any(|i| i.iid == 2),
            "the Lv.3 (lowest) was bounced by the [Security] first clause"
        );
        // Without a legal link host, the checked card goes to trash (§13-1-8-4).
        assert!(
            !c.players[0].battle.iter().any(|i| !i.links().is_empty())
                && !c.players[1].battle.iter().any(|i| !i.links().is_empty()),
            "no Digimon received a link card from the [Security] resolution"
        );
        assert!(
            c.players[1].trash.iter().any(|x| x == "BT24-091"),
            "the checked security card was trashed, not linked"
        );
    }
    use crate::state_selection_test_support::{input as state_input, instance as state_instance};

    fn state_selection_answer<'r>(
        engine: &mut Engine<'r>,
        registry: &'r Registry,
        raw: Answer,
    ) -> Result<StepResult, Box<dyn std::error::Error>> {
        let d = engine.decision().ok_or("expected a real pause")?;
        assert!(d.is_explained());
        let answer = match raw {
            Answer::Optional(_) => raw,
            Answer::Bool(false) if matches!(d.kind, DecisionKind::Optional { .. }) => {
                Answer::Optional(None)
            }
            other => d.kind.selected_answer(other),
        };
        Ok(crate::state_selection_test_support::input(
            engine,
            registry,
            Err(answer),
        ))
    }

    #[test]
    fn state_selection_active_ts_target_does_not_cancel_independent_link()
    -> Result<(), Box<dyn std::error::Error>> {
        let registry = Registry::new(crate::cards::all_cards());
        for (rested, has_opponent) in [(false, true), (true, true), (true, false)] {
            // Trusted snapshot: Submarimon is a blue TS host accepted by the printed link condition.
            let mut game = Game::new();
            game.phase = Phase::Main;
            game.turn_count = 3;
            game.memory = 10;
            game.next_iid = 30;
            game.players[0].deck = vec!["ST1-03".into(); 4];
            game.players[1].deck = vec!["ST1-03".into(); 4];

            game.players[0].battle = vec![
                state_instance(1, &["BT24-024"], rested),
                state_instance(2, &["BT24-024"], true),
                state_instance(3, &["ST1-03"], true),
            ];
            game.players[0].hand = vec![CARD.number.into()];
            if has_opponent {
                game.players[1].battle = vec![state_instance(10, &["ST1-03"], false)];
            }
            let mut engine = Engine::new(game, &registry);
            assert_eq!(
                state_input(
                    &mut engine,
                    &registry,
                    Ok(Action::UseOption {
                        player: 0,
                        hand_idx: 0
                    })
                ),
                StepResult::AwaitDecision
            );
            if has_opponent {
                let d = engine.decision().ok_or("unsuspend after actual return")?;
                assert_eq!(d.prompt.label.as_ref(), Some(&*UNSUSPEND_PICK));
                let DecisionKind::ChooseDigimon {
                    options, min, max, ..
                } = d.kind.selection_kind()
                else {
                    return Err("TS selection".into());
                };
                assert_eq!(options, &vec![1, 2]);
                assert_eq!((*min, *max), (1, 1));
                assert_eq!(
                    state_selection_answer(&mut engine, &registry, Answer::Iids(vec![1]))?,
                    StepResult::AwaitDecision
                );
            }
            assert_eq!(
                engine
                    .decision()
                    .ok_or("independent link choice")?
                    .prompt
                    .label
                    .as_ref(),
                Some(&*LINK_TARGET)
            );
            assert_eq!(
                state_selection_answer(&mut engine, &registry, Answer::Iids(vec![1]))?,
                StepResult::Idle
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .map(|i| i.suspended),
                Some(rested && !has_opponent)
            );
            assert_eq!(
                engine.committed().players[0]
                    .battle
                    .iter()
                    .find(|i| i.iid == 1)
                    .map(|i| i.links().to_vec()),
                Some(vec![CARD.number.to_string()])
            );
            for iid in [2, 3] {
                assert_eq!(
                    engine.committed().players[0]
                        .battle
                        .iter()
                        .find(|i| i.iid == iid)
                        .map(|i| i.suspended),
                    Some(true)
                );
            }
            assert_eq!(engine.committed().memory, 5);
        }
        Ok(())
    }
}
