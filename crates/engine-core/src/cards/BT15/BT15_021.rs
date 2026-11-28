//! BT15-021 Gomamon (X Antibody)（ゴマモンX抗体） — Digimon / Blue / Lv.3 / DP 1000 / play 3 / digivolve Blue 0
//!   from Lv.2
//! Traits: Sea Beast · X-Antibody · Form Rookie · Attribute Vaccine
//! [Special Digivolution Condition] [Digivolve] [Gomamon]: Cost 0
//! [Effect]
//!   [On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with the [Sea Beast],
//!     [Plesiosaur], [Beastkin] or [X Antibody] trait among them to the hand. Return the rest to the
//!     bottom of the deck.
//! [Inherited] [When Attacking] [Once Per Turn] 1 of your opponent's Digimon with as many or fewer
//!     digivolution cards as this Digimon can't attack until the end of their turn.
//! [Security] (none)
//! Q&A: Q2505 — the inherited "can't attack" binds at activation: once the target's digivolution-card
//!   count is ≤ this Digimon's at that instant, it can't attack until the end of your opponent's turn
//!   EVEN IF its count later rises (the restriction is a duration, not a continuous re-check).
//!
//! References: §2-3-1-2.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::bt15_021::GROUP_ADD_TRAIT;

use crate::decision::prompt::catalog::bt15_021::ADD_PICK;
use crate::decision::prompt::catalog::bt15_021::CANT_ATTACK_PICK;

/// "[Sea Beast], [Plesiosaur], [Beastkin] or [X Antibody] trait." `[X Antibody]` canonical = "X-Antibody".
fn matches_trait(d: &impl CardTraits) -> bool {
    crate::card_query::catalog::bt15_021::TRAIT_EXACT_1.matches(&d)
        || crate::card_query::catalog::bt15_021::TRAIT_EXACT_2.matches(&d)
        || crate::card_query::catalog::bt15_021::TRAIT_EXACT_3.matches(&d)
        || crate::card_query::catalog::bt15_021::TRAIT_EXACT_4.matches(&d)
}

/// `iid`'s digivolution-card count (cards under the top). 0 for an unknown iid.
fn dv_count(game: Board<'_>, iid: Iid) -> usize {
    game.instance(&iid)
        .map(|i| i.digivolution_len())
        .unwrap_or(0)
}

fn reveal_add(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let eligible: Vec<DeckOffset> = revealed_offsets_where(&reveal, matches_trait);
            let groups = vec![RevealGroup {
                label: GroupLabel::Text(GROUP_ADD_TRAIT.clone()),
                eligible,
                min: 1,
                max: 1,
            }];
            let to_hand_offsets =
                ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &ADD_PICK)?;
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(to_hand_offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

fn inherited_cant_attack(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let Event::Attacking { iid, .. } = &ctx.event else {
        return Ok(Outcome::Nothing);
    };
    if *iid != me {
        return Ok(Outcome::Nothing); // self-trigger: only when the carrier attacks
    }
    // "with as many or fewer digivolution cards as this Digimon" — the carrier's own dv-count cap.
    let cap = dv_count(ctx.game, me);
    let cands: Vec<Iid> = ctx
        .all_digimons(Filter::opponent_digimon())
        .into_iter()
        .filter(|iid| dv_count(ctx.game, iid.clone()) <= cap)
        .collect();
    if cands.is_empty() {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &CANT_ATTACK_PICK)?
            .first()
        {
            Some(target) => Outcome::Sequence(vec![Op::Restrict {
                iid: target.clone(),
                restriction: Restriction::Attack,
                duration: Duration::UntilNextTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT15-021",
    name: "ゴマモンX抗体",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Vaccine,
    form: Form::Rookie,
    level: CardNumber::new(3),
    dp: CardNumber::new(1000),
    play_cost: CardNumber::new(3),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
        // [Special Digivolution Condition] [Digivolve] [Gomamon]: Cost 0
        DigivolveReq {
            cost: 0,
            name_exact: Some("ゴマモン"),
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::SEA_BEAST, crate::TypeTrait::X_ANTIBODY],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0, 1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play] [When Digivolving]",
                "【登場時】【進化時】",
                "【登場時】【進化時】",
                "【登场时】【进化时】",
            )),
            text: PromptText::new(
                "[On Play] [When Digivolving] Reveal the top 3 cards of your deck. Add 1 card with the [Sea Beast], [Plesiosaur], [Beastkin] or [X Antibody] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】【進化時】自分のデッキの上から3枚オープンする。その中の特徴に「海獣型」/「首長竜型」/「獣人型」/「X抗体」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】【進化時】從我方卡組最上面翻開3張卡片。將其中1張擁有「海獸型」/「蛇頸龍型」/「獸人型」/「X抗體」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】【进化时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“海兽型”/“长颈龙型”/“兽人型”/“X抗体”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[2],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking] [Once Per Turn]",
                "【アタック時】［ターンに1回］",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking] [Once Per Turn] 1 of your opponent's Digimon with as many or fewer digivolution cards as this Digimon can't attack until the end of their turn.",
                "【アタック時】［ターンに1回］相手のターン終了まで、進化元の枚数がこのデジモン以下の相手のデジモン1体はアタックできない。",
                "【攻擊時】［每回合1次］在對方回合結束前，對方1隻進化元卡張數少於等於此數碼寶貝的數碼寶貝無法攻擊。",
                "【攻击时】[每回合1次]直到对方的回合结束为止，对方1只进化源张数不多于此数码宝贝进化源张数的数码宝贝无法进行攻击。",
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
                run: |ctx| reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| reveal_add(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_cant_attack(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEA_BEAST: CardDef = CardDef {
        number: "T-SB",
        name: "Seabeastmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::SEA_BEAST],
        ..CardDef::EMPTY
    };
    static XANTI: CardDef = CardDef {
        number: "T-XA",
        name: "Xmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::X_ANTIBODY],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PL",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-UND",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Gomamon special digivolve line registered.
    #[test]
    fn special_digivolve_from_gomamon() {
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.name_exact == Some("ゴマモン") && r.cost == 0)
        );
        // [X Antibody] trait is canonical "X-Antibody" (hyphen).
        assert!(
            CARD.traits
                .iter()
                .copied()
                .map(crate::TypeTrait::as_str)
                .collect::<Vec<_>>()
                .contains(&"X抗体")
        );
    }

    // [On Play]: reveal top 3, add the [Sea Beast] (and an [X-Antibody] is also eligible), rest to bottom.
    #[test]
    fn reveals_and_adds_trait_card() {
        let reg = Registry::new(vec![&CARD, &SEA_BEAST, &XANTI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT15-021".into()];
        // deck top (Vec tail) → bottom: PLAIN, SEA_BEAST, XANTI.
        g.players[0].deck = vec!["T-XA".into(), "T-SB".into(), "T-PL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut grouped_opts: Option<usize> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                DecisionKind::ChooseGrouped { .. } => {
                    grouped_opts = Some(0);
                    // revealed offsets: 0=T-PL (ineligible), 1=T-SB, 2=T-XA → add T-SB (offset 1).
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(grouped_opts.is_some(), "the add pick was offered");
        let c = e.committed();
        // The added card is one of the trait cards (the eligible set excludes T-PL).
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SB" || x == "T-XA"),
            "added a [Sea Beast]/[X-Antibody] card"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PL"),
            "the plain card was not added"
        );
    }

    // inherited [When Attacking]: bind a ≤-dv-count opponent (Q2505).
    #[test]
    fn inherited_restricts_le_dv_opponent() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &OPP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 5;
        g.next_iid = 50;
        // Carrier: a top with Gomamon(X) buried + 1 more dv card → carrier dv-count = 2.
        g.players[0]
            .battle
            .push(inst(1, &["BT15-021", "T-UND", "T-CAR"]));
        // Opponent with 1 dv card (≤ 2) → eligible.
        g.players[1].battle.push(inst(20, &["T-UND", "T-OPP"]));
        g.players[1].security = vec![SecCard::down("T-OPP".into())];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![20])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 20)
            .expect("opp on field");
        assert!(
            opp.buffs()
                .iter()
                .any(|b| matches!(b.kind, BuffKind::Restrict(Restriction::Attack))),
            "the ≤-dv opponent can't attack"
        );
    }

    static SRC2: CardDef = CardDef {
        number: "T-S2",
        name: "Src2mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(2),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: same reveal-add effect, fired via digivolving into Gomamon (X Antibody).
    #[test]
    fn when_digivolving_reveals_and_adds_trait_card() {
        let reg = Registry::new(vec![&CARD, &SRC2, &SEA_BEAST, &XANTI, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-S2"]));
        g.players[0].hand = vec!["BT15-021".into()];
        // §8-1-3 draw pops the tail first; the reveal-3 set sits below it.
        g.players[0].deck = vec!["T-XA".into(), "T-SB".into(), "T-PL".into(), "T-S2".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut grouped_opts: Option<usize> = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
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
                DecisionKind::ChooseGrouped { .. } => {
                    grouped_opts = Some(0);
                    e.answer_choice(Answer::Indices(vec![1]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(grouped_opts.is_some(), "the add pick was offered");
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-SB" || x == "T-XA"),
            "added a [Sea Beast]/[X-Antibody] card"
        );
    }

    #[test]
    fn public_add_one_cannot_be_declined() {
        for seat in [0, 1] {
            let filler = &crate::cards::card_bt1_010::CARD;
            let reg = Registry::new(vec![&CARD, filler]);
            let mut g = Game::new();
            g.turn = 0;
            g.phase = Phase::Main;
            g.turn_count = 4;
            g.memory = 10;
            g.next_iid = 100;
            g.players[0].hand = vec![CARD.number.into()];
            g.players[0].deck = vec![
                filler.number.into(),
                filler.number.into(),
                CARD.number.into(),
            ];
            let mut e = Engine::new(crate::cards::common::choice_obligation_seat(g, seat), &reg);
            assert_eq!(
                crate::cards::common::act_with_placement_order(
                    &mut e,
                    Action::PlayFromHand {
                        player: seat,
                        idx: 0
                    }
                ),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![])),
                StepResult::AwaitDecision
            );
            assert_eq!(
                crate::cards::common::resume_with_placement_order(&mut e, Answer::Indices(vec![0])),
                StepResult::Idle
            );
            assert_eq!(e.committed().players[seat].hand.len(), 1);
            assert!(
                e.committed().players[seat]
                    .hand
                    .iter()
                    .any(|c| c.number() == CARD.number)
            );
        }
    }
}
