//! EX7-070 Der Blitz（デルブリッツ） — Black Option, play cost 6, [Three Musketeers].
//! [Effect]
//!   When effects trash this card from digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's
//!     Digimon.
//!   While you have a [Three Musketeers] trait Digimon, you may ignore this card's color requirements.
//!   [Main] Delete 1 of your opponent's Digimon with the lowest play cost. Then, place this card as
//!     the bottom digivolution card of 1 of your [Three Musketeers] trait Digimon.
//! [Inherited] (none — Options have no inherited box)
//! [Security] [Security] Delete 1 of your opponent's Digimon with the lowest play cost.
//!
//! Boxes:
//!
//! - effect[0] inherited trash reactor: ＜De-Digivolve 1＞ 1 opponent Digimon.
//!
//! - effect[1] `[Main]`: delete the lowest-cost opponent Digimon, then freshly place THIS Option
//!   under a non-token [3M] host.
//!
//! - effect[2] `[Security]`: delete 1 opponent Digimon with the lowest play cost (same body, no
//!   place).
//!
//! References: §4-22.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex7_070::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::ex7_070::LOWEST_DELETE;
use crate::decision::prompt::catalog::ex7_070::PLACE_HOST;

/// `color_waiver`: while the controller has a [Three Musketeers]-trait Digimon in play (§4-22).
fn has_three_musketeers(pctx: &PersistentCtx) -> bool {
    pctx.game.battle(pctx.controller).any(|i| {
        top_card_def(pctx.game, pctx.registry, i.iid()).is_some_and(|d| {
            d.is_digimon() && crate::card_query::catalog::ex7_070::TRAIT_EXACT_1.matches(&d)
        })
    })
}

/// A field [Three Musketeers] Digimon (non-token — cards can't be placed under a token, §4-4-2 host
/// candidates exclude tokens).
fn is_three_musketeers_host(ctx: &Ctx, iid: Iid) -> bool {
    top_card_def(ctx.game, ctx.registry, iid).is_some_and(|d| {
        d.is_digimon()
            && !d.is_token()
            && crate::card_query::catalog::ex7_070::TRAIT_EXACT_1.matches(&d)
    })
}

/// The inherited-slot reactor: when an effect trashes this dv card, ＜De-Digivolve 1＞ an opponent
/// Digimon.
fn on_trashed_dedigivolve(ctx: &Ctx) -> RunResult {
    let Event::ThisDigivolutionCardTrashed { .. } = ctx.event.clone() else {
        return Ok(Outcome::Nothing);
    };
    if let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    {
        return Ok(Outcome::Sequence(vec![Op::DeDigivolve {
            iid: target,
            max: 1,
        }]));
    }
    Ok(Outcome::Nothing)
}

/// `[Main]`: delete 1 opponent Digimon with the lowest play cost, then place this Option under a [3M]
/// Digimon.
fn main_delete_place(ctx: &Ctx) -> RunResult {
    let Some(delete) = pick_lowest_delete(ctx)? else {
        return place_under_three_musketeers(ctx);
    };
    Ok(Outcome::then_sequence(vec![delete], |ctx, _applied| {
        place_under_three_musketeers(ctx)
    }))
}

/// The lowest-cost target is a typed pick over the shared current-cost extreme candidates.
fn pick_lowest_delete(ctx: &Ctx) -> Result<Option<Op>, NeedDecision> {
    let lowest = extreme_play_cost_iids(
        ctx,
        ctx.all_digimons(Filter::opponent_digimon()),
        Extreme::Lowest,
    );
    let target = match lowest.as_slice() {
        [] => None,
        [only] => Some(only.clone()),
        _ => ctx
            .pick_from_iids_prompt(lowest, 1, 1, &LOWEST_DELETE)?
            .first()
            .cloned(),
    };
    Ok(target.map(|iid| Op::Delete { iid }))
}

/// `[Security]`: delete 1 opponent Digimon with the lowest play cost.
fn security_delete(ctx: &Ctx) -> RunResult {
    Ok(match pick_lowest_delete(ctx)? {
        Some(delete) => Outcome::Sequence(vec![delete]),
        None => Outcome::Nothing,
    })
}

/// Read legal non-token hosts only after the preceding delete has resolved.
fn place_under_three_musketeers(ctx: &Ctx) -> RunResult {
    let hosts: Vec<Iid> = ctx
        .all_digimons(Filter::your_digimon())
        .into_iter()
        .filter(|iid| is_three_musketeers_host(ctx, iid.clone()))
        .collect();
    if !hosts.is_empty()
        && let Some(host) = ctx
            .pick_from_iids_prompt(hosts, 1, 1, &PLACE_HOST)?
            .into_iter()
            .next()
    {
        return Ok(Outcome::Sequence(vec![Op::PlaceThisOptionUnderDigimon {
            host,
        }]));
    }
    Ok(Outcome::Nothing)
}

pub static CARD: CardDef = CardDef {
    number: "EX7-070",
    name: "デルブリッツ",
    card_type: CardType::Option,
    colors: &[Color::Black],
    play_cost: CardNumber::new(6),
    traits: &[crate::TypeTrait::THREE_MUSKETEERS],
    color_waiver: Some(has_three_musketeers),
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "security-1",
            registrations: &[2],
            section: EffectSection::Security,
            heading: Some(PromptText::new(
                "[Security]",
                "【セキュリティ】",
                "【安全區】",
                "【安防】",
            )),
            text: PromptText::new(
                "[Security] Delete 1 of your opponent's Digimon with the lowest play cost.",
                "【セキュリティ】最も登場コストの低い相手のデジモン1体を消滅させる。",
                "【安全區】消滅對方1隻登場消耗值最低的數碼寶貝。",
                "【安防】消灭对方1只登场费用最低的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-1",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Main]",
                "【メイン】",
                "【主要】",
                "【主要】",
            )),
            text: PromptText::new(
                "[Main] Delete 1 of your opponent's Digimon with the lowest play cost. Then, place this card as the bottom digivolution card of 1 of your [Three Musketeers] trait Digimon.",
                "【メイン】最も登場コストの低い相手のデジモン1体を消滅させる。その後、このカードを特徴に「三銃士」を持つ自分のデジモン1体の進化元の下に置く。",
                "【主要】消滅對方1隻登場消耗值最低的數碼寶貝。之後，將這張卡片放置在我方1隻擁有「三槍手」特徵的數碼寶貝的進化元下面。",
                "【主要】消灭对方1只登场费用最低的数码宝贝。此后，将此卡牌置于我方1只拥有“三枪手”特征的数码宝贝进化源最下方。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When effects trash this card from digivolution cards, ＜De-Digivolve 1＞ 1 of your opponent's Digimon.",
                "このカードが進化元から効果で破棄されたとき、相手のデジモン1体を≪退化1≫。",
                "這張卡片因效果而從進化元中被廢除時，將對方1隻數碼寶貝《退化1》。",
                "当此卡牌因效果从进化源中被丢弃时，将对方的1只数码宝贝《退化1》。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::ThisDigivolutionCardTrashed,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_trashed_dedigivolve(ctx),
            },
        ),
        Effect::option_use(EffectProgram {
            turn: TurnScope::Unmarked,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| main_delete_place(ctx),
        }),
        Effect::new(
            When::Security,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Security,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| security_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    // A [3M] host (the place-under target).
    static MUSK: CardDef = CardDef {
        number: "T-MUSK",
        name: "Muskmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        traits: &[crate::TypeTrait::THREE_MUSKETEERS],
        ..CardDef::EMPTY
    };
    // A cheap opponent Digimon (the lowest-play-cost delete target).
    static CHEAP: CardDef = CardDef {
        number: "T-CHEAP",
        name: "Cheapmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    static PRICEY: CardDef = CardDef {
        number: "T-PRICEY",
        name: "Priceymon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Driver for the inherited-slot reactor: an effect-play whose [On Play] trashes the BOTTOM
    // digivolution card of the controller's [3M] Digimon — the only way that box is ever reached.
    static DV_TRASHER: CardDef = CardDef {
        number: "T-DVT",
        name: "Dvtrashermon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(2),
        effects: &[Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    let host = ctx
                        .all_digimons(
                            crate::FilterData::your_digimon().exclude(ctx.self_iid.clone()),
                        )
                        .into_iter()
                        .find(|iid| is_three_musketeers_host(ctx, iid.clone()));
                    Ok(match host {
                        Some(iid) => {
                            crate::OutcomeData::Sequence(vec![crate::OpData::TrashDigivolutionAt {
                                iid: iid.clone(),
                                stack_indices: vec![0]
                                    .into_iter()
                                    .map(|position| {
                                        crate::SelectedUnderCardData::test_selected(
                                            iid.clone(),
                                            position,
                                        )
                                    })
                                    .collect(),
                                count: None,
                            }])
                        }
                        None => crate::OutcomeData::Nothing,
                    })
                },
            },
        )],
        ..CardDef::EMPTY
    };

    fn reg() -> Registry {
        Registry::new(vec![&CARD, &MUSK, &CHEAP, &PRICEY, &DV_TRASHER])
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 3;
        g.next_iid = 60;
        g
    }

    // The [3M] colour waiver is live while the controller has a [3M] Digimon on the field.
    #[test]
    fn color_waiver_reads_three_musketeers() {
        let reg = Registry::new(vec![&CARD, &MUSK, &CHEAP]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-MUSK"]));
        let pctx = PersistentCtx::test_unbudgeted(&g, &reg, 1, 0);
        assert!(
            has_three_musketeers(&pctx),
            "a [3M] Digimon waives the colour requirement"
        );
        // A non-[3M] Digimon does NOT waive.
        let mut g2 = base_game();
        g2.players[0].battle.push(inst(1, &["T-CHEAP"]));
        let pctx2 = PersistentCtx::test_unbudgeted(&g2, &reg, 1, 0);
        assert!(
            !has_three_musketeers(&pctx2),
            "a non-[3M] Digimon does not waive"
        );
    }

    // [Main]: delete the lowest-play-cost opponent Digimon, then place this Option as the BOTTOM
    // digivolution card of your [3M] Digimon.
    #[test]
    fn main_deletes_lowest_cost_then_places_under_host() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9; // Option play cost 6
        g.players[0].battle.push(inst(1, &["T-MUSK"])); // the [3M] host
        g.players[0].hand = vec!["EX7-070".into()];
        g.players[1].battle.push(inst(20, &["T-CHEAP"])); // play cost 2 — the lowest
        g.players[1].battle.push(inst(21, &["T-PRICEY"])); // play cost 9
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::UseOption {
                player: 0,
                hand_idx: 0,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(
            e.decision().unwrap().prompt.label.as_ref(),
            Some(PLACE_HOST.text())
        );
        assert!(e.game().players[1].battle.iter().all(|i| i.iid != 20));
        assert!(e.game().players[1].trash.iter().any(|c| c == "T-CHEAP"));
        assert_eq!(e.answer_choice(Answer::Iids(vec![1])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 20),
            "the cost-2 Digimon was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 21),
            "the cost-9 Digimon was not the lowest"
        );
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .map(|i| i.stack()),
            Some(vec!["EX7-070".to_string(), "T-MUSK".to_string()]),
            "the Option went UNDER the host as its bottom digivolution card"
        );
        assert!(
            !c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX7-070".to_string()),
            "so it did not fall to the §9-1-5 trash default"
        );
        assert_eq!(c.memory, 9 - 6);
    }

    #[test]
    fn main_without_a_delete_target_still_places_under_a_host() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 9;
        g.players[0].battle.push(inst(1, &["T-MUSK"]));
        g.players[0].hand = vec!["EX7-070".into()];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::UseOption {
                player: 0,
                hand_idx: 0,
            },
            &[Answer::Iids(vec![1])],
        );
        assert_eq!(
            e.committed().players[0].battle[0].stack(),
            ["EX7-070".to_string(), "T-MUSK".to_string()]
        );
    }

    // The inherited-slot reactor: an effect trashing this card out of the digivolution cards
    // ＜De-Digivolve 1＞s an opponent Digimon.
    #[test]
    fn trashed_from_dv_dedigivolves_opponent() {
        let reg = reg();
        let mut g = base_game();
        g.memory = 5; // the driver costs 2
        g.players[0].battle.push(inst(1, &["EX7-070", "T-MUSK"]));
        g.players[0].hand = vec!["T-DVT".into()];
        g.players[1].battle.push(inst(20, &["T-CHEAP", "T-MUSK"]));
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::PlayFromHand { player: 0, idx: 0 },
            &[Answer::Iids(vec![20])],
        );
        let c = e.committed();
        assert_eq!(
            c.players[1]
                .battle
                .iter()
                .find(|i| i.iid == 20)
                .map(|i| i.stack()),
            Some(vec!["T-CHEAP".to_string()]),
            "＜De-Digivolve 1＞ took the top card off"
        );
        assert!(
            c.players[0]
                .trash
                .iter()
                .any(|card| card.number() == &"EX7-070".to_string()),
            "the Option itself was the trashed digivolution card"
        );
    }

    // [Security]: checked from security, it deletes the attacker's side's lowest-play-cost Digimon.
    #[test]
    fn security_deletes_lowest_cost() {
        let reg = reg();
        let mut g = base_game();
        g.turn = 1; // the opponent attacks into our security
        g.memory = -3;
        g.players[0].security = vec![SecCard::down("EX7-070".into())];
        g.players[1].battle.push(inst(20, &["T-PRICEY"])); // the attacker, play cost 9
        g.players[1].battle.push(inst(21, &["T-CHEAP"])); // play cost 2 — the lowest
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Attack {
                attacker: 20,
                target: crate::AttackTargetData::Player,
            },
            &[],
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().all(|i| i.iid != 21),
            "the cost-2 Digimon was deleted by the security effect"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 20),
            "the cost-9 attacker survived"
        );
    }
}
