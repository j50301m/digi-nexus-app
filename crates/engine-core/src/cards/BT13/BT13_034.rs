//! BT13-034 Kudamon（クダモン） — Yellow Digimon, Lv.3, DP 1000, play cost 3, Rookie, Vaccine, [Holy Beast].
//! Digivolve: Yellow Lv.2: Cost 0.
//! Effect: [On Play] Reveal the top 3 cards of your deck. Add 1 yellow Digimon card with the
//!         [Vaccine] trait and 1 yellow Tamer card among them to the hand. Place the rest at the
//!         bottom of the deck in any order.
//! Inherited: [When Attacking][Once per Turn] If there're 6 or fewer total cards in both players'
//!            security stacks, 1 of your opponent's Digimon gets -2000 DP for the turn.
//! Security: (none)
//!
//! - `[On Play]` reveal-add (two-distinct reveal idiom, BT11-007): reveal top 3, add up to TWO
//!   DISTINCT cards — group A = a yellow DIGIMON with [Vaccine] (the §2-3-2 attribute cell the "[Vaccine]
//!   trait" wording references, or a rule-trait "[Vaccine]"), group B = a yellow TAMER. The Tamer
//!   pick excludes the offset taken by the Digimon pick (two distinct cards). Rest → deck bottom.
//!
//! - inherited `[When Attacking][Once per Turn]`: the BT13 Kudamon-line shared box (036/037/038/041
//!   carry the same inherited) — if both security stacks total ≤6 (Q2287), -2000 DP to 1 opponent
//!   Digimon for the turn.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt13_034::GROUP_YELLOW_VACCINE_DIGIMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt13_034::GROUP_YELLOW_TAMER;

use crate::decision::prompt::catalog::bt13_034::REVEAL_DIGIMON_PROMPT;
use crate::decision::prompt::catalog::bt13_034::REVEAL_TAMER_PROMPT;

/// The shared inherited `[When Attacking][Once per Turn]` body for the BT13 Kudamon line
/// (034/036/037/038/041): "If there're 6 or fewer total cards in both players' security stacks, 1
/// of your opponent's Digimon gets -2000 DP for the turn."
pub fn kudamon_inherited_minus2000(ctx: &Ctx) -> RunResult {
    let total: usize = (0..2usize)
        .map(|__seat| ctx.game.security_len(__seat))
        .sum();
    if total > 6 {
        return Ok(Outcome::Nothing);
    }
    // Mandatory (no "you may") on at least one opponent Digimon.
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &MINUS2000_PROMPT)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::ModifyDp {
        iid: target,
        delta: -2000,
        duration: Duration::ThisTurn,
    }]))
}

/// Shared prompt for the BT13 Kudamon-line inherited -2000 DP pick.
pub(crate) use crate::decision::prompt::catalog::bt13_034::MINUS2000_PROMPT;

/// A yellow Digimon with the [Vaccine] trait — the §2-3-2 attribute cell the "[Vaccine] trait" wording
/// references (BT11-007 convention), plus a rule-trait "[Vaccine]".
fn yellow_vaccine_digimon(d: &impl CardTraits) -> bool {
    d.is_digimon_card()
        && d.printed_colors().contains(&Color::Yellow)
        && crate::card_query::catalog::bt13_034::TRAIT_EXACT_1.matches(&d)
}

fn on_play(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            let offsets_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let digimon_offsets = offsets_where(&yellow_vaccine_digimon);
            let tamer_offsets = offsets_where(&|d| {
                d.card_type() == CardType::Tamer && d.printed_colors().contains(&Color::Yellow)
            });
            // ONE window: both adds are roles over the same reveal — "two distinct cards" is
            // the window's unconditional cross-role exclusion.
            let sets = ctx.pick_roles_from_revealed_prompt(
                &reveal,
                vec![
                    RevealRoleSpec {
                        label: REVEAL_DIGIMON_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_YELLOW_VACCINE_DIGIMON.clone()),
                            eligible: digimon_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                    RevealRoleSpec {
                        label: REVEAL_TAMER_PROMPT.clone(),
                        groups: vec![RevealGroup {
                            label: GroupLabel::Text(GROUP_YELLOW_TAMER.clone()),
                            eligible: tamer_offsets,
                            min: 1,
                            max: 1,
                        }],
                    },
                ],
                &REVEAL_ROLES_WINDOW,
            )?;
            let mut to_hand_offsets: Vec<DeckOffset> = sets.first().cloned().unwrap_or_default();
            to_hand_offsets.extend(sets.get(1).cloned().unwrap_or_default());
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

pub static CARD: CardDef = CardDef {
    number: "BT13-034",
    name: "クダモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(2),
        cost: 0,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::HOLY_BEAST],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once per Turn] If there're 6 or fewer total cards in both players' security stacks, 1 of your opponent’s Digimon gets -2000 DP for the turn.",
                "【アタック時】[ターンに1回]お互いのセキュリティ合計が6枚以下なら、このターンの間、相手のデジモン1体をDP-2000。",
                "【攻擊時】［每回合1次］若雙方安全區卡片合計6張以下，在這個回合，對方1隻數碼寶貝的DP值-2000。",
                "【攻击时】[每回合1次]若双方的安防卡牌合计不多于6张，则本回合中，对方1只数码宝贝的DP-2000。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 yellow Digimon card with the [Vaccine] trait and 1 yellow Tamer card among them to the hand. Place the rest at the bottom of the deck in any order.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「ワクチン種」を持つ黄のデジモンカードと黄のテイマーカード1枚ずつを手札に加える。残りは好きな順番でデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中擁有「疫苗種」特徵的黃色數碼寶貝卡和黃色馴獸師卡各1張加入手牌。其餘卡片依任意順序放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“疫苗种”特征的黄色数码宝贝卡牌和1张黄色驯兽师卡牌加入手牌。剩余的卡牌可自选顺序放回到卡组最下方。",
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
                run: |ctx| on_play(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| kudamon_inherited_minus2000(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y_VAX: CardDef = CardDef {
        number: "T-YV",
        name: "YelVaxmon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        attribute: Attribute::Vaccine,
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static Y_TAMER: CardDef = CardDef {
        number: "T-YT",
        name: "YelTamer",
        card_type: CardType::Tamer,
        colors: &[Color::Yellow],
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
    // High base DP so that after the -2000 debuff the defender still survives the battle vs the
    // 5000-DP attacker (Kudamon carrying the Y_VAX top) — otherwise it is deleted and `effective_dp`
    // reads 0 regardless of the debuff.
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [On Play]: with a yellow [Vaccine] Digimon AND a yellow Tamer revealed, add BOTH; rest to bottom.
    #[test]
    fn on_play_adds_yellow_vaccine_digimon_and_yellow_tamer() {
        let reg = Registry::new(vec![&CARD, &Y_VAX, &Y_TAMER, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT13-034".into()];
        // tail = top: revealed offsets 0..3 = Y_VAX(o0), Y_TAMER(o1), FILLER(o2).
        g.players[0].deck = vec!["T-FILL".into(), "T-YT".into(), "T-YV".into()];
        let mut e = Engine::new(g, &reg);
        let _ = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        // ONE window: role 0 takes the yellow [Vaccine] Digimon (option 0), role 1 the yellow
        // Tamer (option 1).
        let r = e.answer_choice(Answer::RoleIndices(vec![vec![0], vec![1]]));
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YV".to_string())
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-YT".to_string())
        );
        assert!(
            c.players[0]
                .deck
                .iter()
                .any(|card| card.number() == &"T-FILL".to_string())
        );
    }

    // inherited [When Attacking]: ≤6 total security → -2000 DP to an opponent Digimon.
    #[test]
    fn inherited_minus2000_when_six_or_fewer_security() {
        let reg = Registry::new(vec![&CARD, &Y_VAX, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        // carrier: a top over a buried Kudamon (inherited box live), unsuspended attacker.
        g.players[0].battle.push(inst(1, &["BT13-034", "T-YV"]));
        let mut opp = inst(9, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        g.players[0].security = vec!["T-FILL".into(), "T-FILL".into()];
        g.players[1].security = vec!["T-FILL".into(), "T-FILL".into()]; // total 4 ≤ 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![9])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            7000,
            "-2000 from 9000"
        );
    }

    // >6 total security → the inherited box does nothing.
    #[test]
    fn inherited_inactive_above_six_security() {
        let reg = Registry::new(vec![&CARD, &Y_VAX, &OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["BT13-034", "T-YV"]));
        let mut opp = inst(9, &["T-OPP"]);
        opp.suspended = true;
        g.players[1].battle.push(opp);
        g.players[0].security = vec!["T-FILL".into(); 4];
        g.players[1].security = vec!["T-FILL".into(); 4]; // total 8 > 6
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(9),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            if let Some(DecisionKind::OrderCards {
                constraints,
                selected,
                ..
            }) = e.decision().map(|d| &d.kind)
            {
                let order = constraints
                    .complete_order(selected, selected)
                    .expect("valid default order");
                r = e.answer_choice(Answer::Indices(order));
                continue;
            }

            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert_eq!(
            crate::effective_dp(e.committed(), &reg, 9),
            9000,
            "unchanged"
        );
    }
}
