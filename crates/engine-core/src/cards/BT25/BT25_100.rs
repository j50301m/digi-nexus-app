//! BT25-100 Iron Slash（アイアンスラッシュ） — Option / Black / use cost 3 / [TS] / C / link card.
//! [Effect]
//!   ＜Use Req. ([TS] trait)＞ (Specified cards let you ignore color requirements.)
//!   [Security] Activate this card's [Main] effects.
//!   [Main] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, you may link this card to 1 of
//!     your Digimon on the field without paying the cost.
//! [Link DP] DP+2000
//! [Link Condition] ＜Link＞ [TS] trait: Cost 2 (Plug this card from the hand or battle area
//!   sideways into the specified Digimon in the battle area.)
//! [Link Effect] ＜Collision＞ ＜Piercing＞
//! (ja) ≪使用条件《特徴「TS」》≫【セキュリティ】このカードの【メイン】効果を発揮する。【メイン】
//!   相手のデジモン1体を≪退化2≫。その後、このカードをエリアの自分のデジモン1体にコストを支払わず
//!   リンクできる。[リンクDP] DP+2000 [リンク条件]〈リンク〉特徴「TS」:コスト2
//!   [リンク中効果] ≪衝突≫≪貫通≫
//! Q&A: Q6471, Q6472, Q6473, Q6474.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt25_100::DEDIG_PICK;
use crate::decision::prompt::catalog::bt25_100::LINK_TARGET;

/// The [TS]-trait card predicate for the ＜Use Req.＞ waiver.
fn ts_card(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt25_100::TRAIT_EXACT_1.matches(&d)
}

fn use_requirement(card: &FieldCard<'_>) -> bool {
    ts_card(card)
}

/// Q6473: the controller's field Digimon — battle ∪ breeding — whose CURRENT top satisfies THIS
/// card's `[Link Condition]` (the single legality source `Reader::link_condition_ok`).
fn self_link_candidates(ctx: &Ctx) -> Vec<Iid> {
    let card_id: CardId = CARD.number.to_string();
    ctx.game
        .battle(ctx.controller)
        .chain(ctx.game.breeding(ctx.controller))
        .map(|i| i.iid())
        .filter(|iid| ctx.link_condition_ok(&card_id, ctx.controller, iid))
        .collect()
}

/// The FIRST clause, shared by `[Main]` and `[Security]`: ＜De-Digivolve 2＞ 1 opponent Digimon.
fn dedigivolve_clause(ctx: &Ctx) -> Result<Vec<Op>, NeedDecision> {
    let mut ops = Vec::new();
    if let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIG_PICK)? {
        ops.push(Op::DeDigivolve { iid: t, max: 2 });
    }
    Ok(ops)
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

fn main_hand(ctx: &Ctx) -> RunResult {
    let ops = dedigivolve_clause(ctx)?;
    if ops.is_empty() {
        self_link(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| self_link(ctx)))
    }
}

pub static CARD: CardDef = CardDef {
    number: "BT25-100",
    name: "アイアンスラッシュ",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(3),
    traits: &[crate::TypeTrait::TS],
    link: Some(LinkReq {
        min_level: None,
        traits: &["TS"],
        name: None,
        cost: 2,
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
                "[Main] ＜De-Digivolve 2＞ 1 of your opponent's Digimon. Then, you may link this card to 1 of your Digimon on the field without paying the cost.",
                "【メイン】相手のデジモン1体を≪退化2≫。その後、このカードをエリアの自分のデジモン1体にコストを支払わずリンクできる。",
                "【主要】將對方1隻數碼寶貝《退化2》。之後，這張卡片不需耗費消耗值即可與我方1隻區域的數碼寶貝連線。",
                "【主要】将对方的1只数码宝贝《退化2》。此后，可以不支付费用将此卡牌与我方区域中的1只数码宝贝链接。",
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
    ],
    persistent: &[
        // [Link Effect] <Collision> <Piercing> — constant keywords on the HOST while linked.
        Persistent {
            active_at: ActiveAt::Link,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::Conditional {
                condition: |_| true,
                grants: &[
                    Modifier::Keyword(Property::Collision),
                    Modifier::Keyword(Property::Piercing),
                ],
            },
        },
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
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::TS],
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-OPP3",
        name: "Opp3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPP4: CardDef = CardDef {
        number: "T-OPP4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP5: CardDef = CardDef {
        number: "T-OPP5",
        name: "Opp5mon",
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

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &TS3, &OPP3, &OPP4, &OPP5])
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

    // [Main]: <De-Digivolve 2> strips the opponent's top two digivolution cards, then the Option
    // self-links to the [TS] host for free.
    #[test]
    fn main_dedigivolves_two_then_links() {
        let reg = reg();
        let mut g = game();
        g.players[0].hand = vec!["BT25-100".into()];
        g.players[0].battle.push(inst(1, &["T-TS3"])); // [TS] host (also the Use Req waiver)
        g.players[1]
            .battle
            .push(inst(10, &["T-OPP3", "T-OPP4", "T-OPP5"]));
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
        ); // De-Digivolve target
        assert_eq!(
            e.answer_choice(Answer::Number(2)),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.game().players[1].battle[0].stack(),
            vec!["T-OPP3".to_string()]
        );
        e = Engine::restore(e.snapshot(), &reg);
        assert_eq!(
            e.answer_choice(Answer::Bool(true)),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("opp");
        assert_eq!(
            opp.stack(),
            vec!["T-OPP3".to_string()],
            "＜De-Digivolve 2＞ stripped two"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["BT25-100".to_string()],
            "the Option self-linked"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"BT25-100".to_string()),
            "linked → not trashed"
        );
        assert_eq!(
            c.memory,
            5 - 3,
            "only the use cost 3 was paid (the link was free)"
        );
    }

    // [Link Effect]: the linked host gains <Collision> and <Piercing>; an unlinked Digimon doesn't.
    #[test]
    fn link_grants_collision_and_piercing_to_host() {
        let reg = reg();
        let mut g = game();
        let mut host = inst(1, &["T-TS3"]);
        host.links_mut().push("BT25-100".into());
        g.players[0].battle.push(host);
        g.players[0].battle.push(inst(2, &["T-TS3"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Collision),
            "host gains ＜Collision＞"
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "host gains ＜Piercing＞"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Collision),
            "unlinked gains nothing"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "unlinked gains nothing"
        );
    }

    // Declining the independent link preserves the completed De-Digivolve.
    #[test]
    fn security_activates_dedigivolve_without_linking() {
        let reg = reg();
        let mut g = game();
        g.players[0]
            .battle
            .push(inst(1, &["T-OPP3", "T-OPP4", "T-OPP5"])); // p0 attacker w/ 2 dv cards
        g.players[1].battle.push(inst(5, &["T-TS3"])); // the defender's would-be host
        g.players[1].security = vec![SecCard::down(("BT25-100".to_string()).into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        let mut link_offered = false;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { min: 1, .. } => {
                    e.answer_choice(Answer::Iids(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                // §16-12: declare the full peel (what the engine used to do on its own).
                DecisionKind::ChooseNumber { max, .. } => e.answer_choice(Answer::Number(max)),
                DecisionKind::ChooseDigimon { min: 0, .. } => {
                    link_offered = true;
                    assert_eq!(
                        e.game().players[0].battle[0].stack(),
                        vec!["T-OPP3".to_string()]
                    );
                    e.answer_choice(Answer::Iids(vec![]))
                }
                other => panic!("unexpected security decision: {other:?}"),
            };
        }
        assert!(link_offered);
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let attacker = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("attacker");
        assert_eq!(
            attacker.stack(),
            vec!["T-OPP3".to_string()],
            "the security [Main] ＜De-Digivolve 2＞ stripped the attacker"
        );
        let host = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 5)
            .expect("host");
        assert!(
            host.links().is_empty(),
            "declining self-link leaves the host unchanged"
        );
        assert!(
            c.players[1]
                .trash
                .iter()
                .any(|card| card.number() == &"BT25-100".to_string()),
            "the checked security card was trashed (§13-1-8-4)"
        );
    }
}
