//! EX10-038 Copipemon（コピペモン） — Digimon / Purple / Lv.3 / DP 1000 / play 3 / Stnd./Appmon / System /
//!   [Copy & Paste]/[Leviathan].
//! Digivolve: (no printed colour line — only the SDC).
//!   [Special Digivolution Condition] [Digivolve] Lv.2 w/[Appmon] trait: Cost 0.
//! [Effect]
//!   [On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Appmon] trait and 1 card
//!     with the [Leviathan] trait among them to the hand. Return the rest to the bottom of the deck.
//! [Link DP] +2000 DP
//! [Link Condition] ＜Link＞ [Appmon] trait: Cost 1
//! [Link Effect]
//!   [When Attacking] By trashing 1 of this Digimon's link cards, you may return 1 [Appmon] trait
//!     Digimon card from your trash to the hand.
//! [Inherited] (none)
//!
//! References: Q5117, Q5118, §15-7, §2-6.

use crate::cards::prelude::*;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex10_038::GROUP_APPMON;

/// Group heading, quoted from this card's own faces.
use crate::decision::prompt::catalog::ex10_038::GROUP_LEVIATHAN;

use crate::decision::prompt::catalog::ex10_038::LINK_ATTACK_GATE;
use crate::decision::prompt::catalog::ex10_038::RETURN_PICK;
use crate::decision::prompt::catalog::ex10_038::REVEAL_ADD;

/// effect[0] `[On Play]`: reveal top 3, add 1 [Appmon] + 1 [Leviathan] card, the rest to the deck
/// bottom.
fn on_play_reveal_add(ctx: &Ctx) -> RunResult {
    let p = ctx.controller;
    Ok(Outcome::reveal(
        p,
        3,
        RevealRemainder::DeckBottom,
        move |ctx, batch| {
            let reveal = ctx.revealed(&batch);
            // offset 0 = deck top = the last Vec element; `o < look <= len` keeps the index in range.
            if reveal.is_empty() {
                return Ok(Outcome::Nothing);
            }
            let eligible_where = |pred: &dyn Fn(&RevealedCard) -> bool| -> Vec<DeckOffset> {
                revealed_offsets_where(&reveal, pred)
            };
            let appmon = eligible_where(&|d| {
                crate::card_query::catalog::ex10_038::TRAIT_EXACT_1.matches(&d)
            });
            let leviathan = eligible_where(&|d| {
                crate::card_query::catalog::ex10_038::TRAIT_EXACT_2.matches(&d)
            });
            let groups = vec![
                RevealGroup {
                    label: GroupLabel::Text(GROUP_APPMON.clone()),
                    eligible: appmon.clone(),
                    min: appmon.len().min(1) as u8,
                    max: 1,
                },
                RevealGroup {
                    label: GroupLabel::Text(GROUP_LEVIATHAN.clone()),
                    eligible: leviathan.clone(),
                    min: leviathan.len().min(1) as u8,
                    max: 1,
                },
            ];
            let offsets = ctx.pick_grouped_from_revealed_prompt(&reveal, groups, &REVEAL_ADD)?; // chosen indices == deck offsets
            Ok(Outcome::Sequence(vec![Op::RouteRevealed {
                batch,
                routes: vec![RevealRoute::Hand(offsets)],
                rest: RevealRemainder::DeckBottom,
            }]))
        },
    ))
}

/// "1 [Appmon] trait Digimon card" — the return candidate qualifier.
fn appmon_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && crate::card_query::catalog::ex10_038::TRAIT_EXACT_1.matches(&d)
}

/// "1 [Appmon] trait Digimon card from your trash" — the return candidate set.
fn return_candidates(ctx: &Ctx) -> Vec<(usize, CardId)> {
    ctx.game
        .trash(ctx.controller)
        .iter()
        .enumerate()
        .filter(|(_, c)| ctx.registry.get(c).is_some_and(appmon_digimon))
        .map(|(i, c)| (i, c.clone()))
        .collect()
}

/// `[Link Effect] [When Attacking]` (host = `self_iid`): optional "by trashing 1 of this Digimon's
/// link cards" cost → optionally return 1 [Appmon] Digimon card from your trash to your hand.
static LINK_ATTACK_RETURN_APPMON_STAGES: EffectStage = EffectStage::By(CostClause {
    clause: CostClauseId::By(0),
    offer: CostOffer::Optional(&LINK_ATTACK_GATE),
    payment: CostPlan::One(CostPart::TrashLinks {
        host: CostPlacementHost::This,
        count: 1,
    }),
    benefit: &EffectStage::Process(|ctx, _| {
        let p = ctx.controller;

        // §15-7-2 / §15-8-3-7 (Q3663): the trash is read, and chosen from, on the post-cost
        // board — the link card the cost just trashed is an [Appmon] Digimon card there.
        let cands = return_candidates(ctx);
        if cands.is_empty() {
            return Ok(Outcome::Nothing);
        }
        let opts: Vec<CardId> = cands.iter().map(|(_, c)| c.clone()).collect();
        let Some((trash_idx, _)) = ctx
            .pick_from_cards_prompt(opts, 0, 1, &RETURN_PICK)?
            .first()
            .and_then(|&j| cands.get(j).cloned())
        else {
            return Ok(Outcome::Nothing);
        };

        Ok(Outcome::Sequence(vec![Op::MoveToHand {
            player: p,
            zone: CardZone::Trash,
            indices: vec![trash_idx],
        }]))
    }),
});

pub static CARD: CardDef = CardDef {
    number: "EX10-038",
    name: "コピペモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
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
            colors: &[Color::Purple],
            level: Some(2),
            cost: 0,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::COPY_PASTE, crate::TypeTrait::LEVIATHAN],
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
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[On Play]",
                "【登場時】",
                "【登場時】",
                "【登场时】",
            )),
            text: PromptText::new(
                "[On Play] Reveal the top 3 cards of your deck. Add 1 card with the [Appmon] trait and 1 card with the [Leviathan] trait among them to the hand. Return the rest to the bottom of the deck.",
                "【登場時】自分のデッキの上から3枚オープンする。その中の特徴に「アプモン」を持つカード1枚と特徴に「リヴァイアサン」を持つカード1枚を手札に加える。残りはデッキの下に戻す。",
                "【登場時】從我方卡組最上面翻開3張卡片。將其中1張擁有「APP獸」特徵的卡片和1張擁有「利維坦」特徵的卡片加入手牌。其餘卡片放回卡組下面。",
                "【登场时】翻开我方卡组最上方的3张卡牌。将其中1张拥有“应用兽”特征的卡牌和1张拥有“利维坦”特征的卡牌加入手牌。剩余的卡牌放回到卡组最下方。",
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
                "[When Attacking] By trashing 1 of this Digimon's link cards, you may return 1 [Appmon] trait Digimon card from your trash to the hand.",
                "【アタック時】このデジモンのリンクカード1枚を破棄することで、自分のトラッシュから、特徴に「アプモン」を持つデジモンカード1枚を手札に戻せる。",
                "【攻擊時】廢除1張此數碼寶貝的連線卡片，從我方廢卡區中，可將1張擁有「APP獸」特徵的數碼寶貝卡放回手牌。",
                "【攻击时】可丢弃此数码宝贝的1张链接卡牌，并可以从我方的废弃区中，将1张拥有“应用兽”特征的数码宝贝卡牌放回到手牌中。",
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
                run: |ctx| on_play_reveal_add(ctx),
            },
        ),
        Effect::staged(
            When::WhenAttacking,
            StagedEffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Link,
                uses_per_turn: 0,
                condition: None,
                stages: &LINK_ATTACK_RETURN_APPMON_STAGES,
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // An [Appmon]-trait Digimon (add candidate + trash-return candidate).
    static APPMON_DIG: CardDef = CardDef {
        number: "T-APP",
        name: "Appdig",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(3),
        traits: &[crate::TypeTrait::APPMON],
        ..CardDef::EMPTY
    };
    // A [Leviathan]-trait card (add candidate, no [Appmon]).
    static LEVI: CardDef = CardDef {
        number: "T-LEVI",
        name: "Levimon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::LEVIATHAN],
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
    static HOST: CardDef = CardDef {
        number: "T-HOST",
        name: "Hostmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        traits: &[crate::TypeTrait::APPMON],
        properties: &[Property::LinkPlus(1)],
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

    fn inst(iid: crate::Iid, cards: &[&str], links: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
            .with_links(links.iter().map(|c| c.to_string()).collect())
    }

    fn base() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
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
        assert!(
            test_base_traits(&CARD).any(|t| t == "アプモン")
                && CARD
                    .traits
                    .iter()
                    .copied()
                    .map(crate::TypeTrait::as_str)
                    .collect::<Vec<_>>()
                    .contains(&"リヴァイアサン")
        );
        // BOTH printed lines. The official card prints a cost-area line
        // ("Digivolve Cost 1: Purple 0 from Lv.2") AND the [Special Digivolution Condition].
        assert_eq!(CARD.digivolve.len(), 2, "both printed lines are carried");
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.colors == [Color::Purple] && r.cost == 0 && r.level == Some(2)),
            "the printed cost-area line"
        );
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.traits == ["アプモン"] && r.colors.is_empty() && r.cost == 0)
        );
    }

    // [On Play]: reveal 3 = an [Appmon] Digimon, a [Leviathan] card, a filler → add both, filler to
    // deck bottom.
    #[test]
    fn on_play_adds_appmon_and_leviathan() {
        let reg = Registry::new(vec![&CARD, &APPMON_DIG, &LEVI, &FILLER]);
        let mut g = base();
        // A purple field card for the §4-22 colour requirement.
        g.players[0].battle.push(inst(1, &["T-APP"], &[]));
        g.players[0].hand = vec!["EX10-038".into()];
        // top→down: APPMON_DIG (offset 0), LEVI (1), FILLER (2 = deck front).
        g.players[0].deck = vec!["T-FILL".into(), "T-LEVI".into(), "T-APP".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::ChooseGrouped { groups, .. } => {
                    let picks: Vec<usize> =
                        groups.iter().flat_map(|g| g.eligible.clone()).collect();
                    e.answer_choice(Answer::Indices(picks))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP"),
            "the [Appmon] card was added"
        );
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-LEVI"),
            "the [Leviathan] card was added"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-FILL"),
            "the filler is NOT trashed"
        );
        assert!(
            c.players[0].deck.iter().any(|x| x == "T-FILL"),
            "the filler returned to the deck bottom"
        );
    }

    // [Link Effect] [When Attacking]: by trashing the sole link card, return an [Appmon] Digimon from
    // trash to hand.
    #[test]
    fn link_attack_returns_appmon_from_trash() {
        let reg = Registry::new(vec![&CARD, &HOST, &APPMON_DIG, &OPP]);
        let mut g = base();
        // HOST carries Copipemon as its (only) link card.
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-038"]));
        g.players[0].trash = vec!["T-APP".into(), "T-OPP".into()]; // one [Appmon] Digimon + a non-Appmon
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "T-APP"),
            "the [Appmon] Digimon returned to hand"
        );
        assert!(
            !c.players[0].trash.iter().any(|x| x == "T-APP"),
            "it left the trash"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(
            host.links().is_empty(),
            "the link card was trashed as the cost"
        );
    }

    // Q3663 / Q5117: with NO [Appmon] Digimon in the trash yet, the link card the cost trashes is
    // itself one — the gate must be offered, and that card is then the return candidate.
    #[test]
    fn link_card_paid_as_cost_is_itself_the_return_candidate() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-038"]));
        g.players[0].trash = vec!["T-OPP".into()]; // nothing [Appmon] in the trash
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].hand.iter().any(|x| x == "EX10-038"),
            "the link card trashed as the cost came back to hand"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert!(host.links().is_empty(), "the link card paid the cost");
    }

    #[test]
    fn paid_link_cost_stays_trashed_when_its_return_is_declined() {
        let reg = Registry::new(vec![&CARD, &HOST, &OPP]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-038"]));
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                // The sole link auto-pays; decline the return.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX10-038".to_string())
        );
        assert!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .is_some_and(|i| i.links().is_empty())
        );
    }

    // REVERT-PROOF: declining the cost keeps the link card and returns nothing.
    #[test]
    fn declining_the_cost_does_nothing() {
        let reg = Registry::new(vec![&CARD, &HOST, &APPMON_DIG, &OPP]);
        let mut g = base();
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-038"]));
        g.players[0].trash = vec!["T-APP".into()];
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(false)),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-APP"),
            "the [Appmon] card stayed in the trash"
        );
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["EX10-038".to_string()],
            "the link card stayed"
        );
    }

    // §15-7-5: nothing [Appmon] in the trash and the link card paying the cost is not [Appmon]
    // either — the gate is still offered and saying yes really trashes the link card.
    #[test]
    fn the_link_gate_is_offered_with_nothing_to_return() {
        // A non-[Appmon] link card, so the cost feeds the trash nothing eligible.
        static PLAIN_LINK: CardDef = CardDef {
            number: "T-PLINK",
            name: "Plainlink",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            level: CardNumber::new(3),
            dp: CardNumber::new(1000),
            play_cost: CardNumber::new(3),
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
        let reg = Registry::new(vec![&CARD, &HOST, &OPP, &PLAIN_LINK]);
        let mut g = base();
        // Copipemon is one of the host's link cards (so its [Link Effect] is live), and the cost is
        // paid with the OTHER, non-[Appmon] link card — so nothing eligible reaches the trash.
        // The Appmon host has Link +1, keeping both links legal until the attack cost.
        g.players[0]
            .battle
            .push(inst(1, &["T-HOST"], &["EX10-038", "T-PLINK"]));
        g.players[0].trash = vec!["T-OPP".into()]; // nothing [Appmon] in the trash
        g.players[1].battle.push(inst(10, &["T-OPP"], &[]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut saw_gate = false;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 16 {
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
                DecisionKind::OrderCards {
                    constraints,
                    selected,
                    ..
                } => e.answer_choice(Answer::Indices(
                    constraints
                        .complete_order(&selected, &selected)
                        .expect("valid default order"),
                )),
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
                // The `TrashLinks { picked: true }` cost asks WHICH link pays — the plain one.
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![1])),
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(saw_gate, "the gate is still offered");
        let c = e.committed();
        let host = c.players[0]
            .battle
            .iter()
            .find(|i| i.iid == 1)
            .expect("host");
        assert_eq!(
            host.links(),
            vec!["EX10-038".to_string()],
            "the cost really was paid — the plain link card is gone"
        );
        assert!(
            c.players[0].trash.iter().any(|x| x == "T-PLINK"),
            "it landed in the trash, but is not an [Appmon] Digimon to return"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-PLINK"),
            "nothing came back to hand"
        );
        assert!(
            !e.events()
                .iter()
                .any(|ev| matches!(ev, ClientEvent::ProcessingConditionUnmet { .. })),
            "the cost was executed — no §15-7-2 line"
        );
    }

    // "Add 1 [Appmon] and 1 [Leviathan]" over one reveal where a card eligible for BOTH slots sits on
    // TOP of the deck — the position a greedy pick grabs first. With a [Appmon]-only card right
    // behind it the reveal supports a max matching of 2 ("add as many as possible", the
    // Q1798-family read), so the one-card answer is an under-add the engine must re-ask,
    // and the two-card answer must land both cards in hand.
    #[test]
    fn overlap_reveal_forces_max_matching_adds() {
        static OV_DUAL: CardDef = CardDef {
            number: "T-OVDUAL",
            name: "Dualmon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            traits: &[crate::TypeTrait::APPMON, crate::TypeTrait::LEVIATHAN],
            ..CardDef::EMPTY
        };
        static OV_SAFE: CardDef = CardDef {
            number: "T-OVSAFE",
            name: "Safemon",
            card_type: CardType::Digimon,
            colors: &[Color::Purple],
            traits: &[crate::TypeTrait::APPMON],
            ..CardDef::EMPTY
        };
        static OV_FILL: CardDef = CardDef {
            number: "T-OVFILL",
            name: "Fillermon",
            card_type: CardType::Digimon,
            colors: &[Color::Blue],
            ..CardDef::EMPTY
        };
        let reg = Registry::new(vec![&CARD, &OV_DUAL, &OV_SAFE, &OV_FILL]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.next_iid = 30;
        g.players[0].hand = vec!["EX10-038".into()];
        // offset 0 = deck top = the LAST element: the dual first, the safe card second.
        g.players[0].deck = vec!["T-OVFILL".into(), "T-OVSAFE".into(), "T-OVDUAL".into()];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut grouped_asks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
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
                    grouped_asks += 1;
                    if grouped_asks == 1 {
                        // The dual alone: both groups "look" satisfied, but the reveal
                        // supports two adds — this must be rejected.
                        e.answer_choice(Answer::Indices(vec![0]))
                    } else {
                        e.answer_choice(Answer::Indices(vec![0, 1]))
                    }
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Indices(vec![])),
            };
        }
        assert!(
            grouped_asks >= 2,
            "the one-card under-add must be rejected and re-asked"
        );
        let c = e.committed();
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVDUAL".to_string()),
            "the dual-eligible card was added"
        );
        assert!(
            c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVSAFE".to_string()),
            "the second slot's card was added too"
        );
        assert!(
            !c.players[0]
                .hand
                .iter()
                .any(|card| card.number() == &"T-OVFILL".to_string()),
            "the filler went back to the deck"
        );
    }
}
