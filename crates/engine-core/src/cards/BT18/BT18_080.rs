//! BT18-080 Oboromon（オボロモン） — Digimon / Purple / Lv.5 / DP 7000 / play cost 7 / Ultimate / Virus / [Undead].
//! Digivolve: Purple Lv.4: Cost 3.
//! Effect: [On Play] [When Digivolving] Delete 1 level 4 or lower red, green, purple or white Digimon.
//!         Then, delete 1 blue, yellow, black or white Tamer with a play cost of 3 or less.
//! Inherited: ＜Retaliation＞ (When only this Digimon is deleted in battle, delete the Digimon it
//!           battled.)
//! Security: (none)
//! Q&A: Q6015 — an effect is FULLY resolved even if the activating card is removed mid-effect, so the
//!      "Then, delete 1 ... Tamer" part still resolves even if Oboromon left during the Digimon delete.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt18_080::DIGIMON_PICK;
use crate::decision::prompt::catalog::bt18_080::TAMER_PICK;

/// Whether `iid`'s EFFECTIVE colours (incl. AddColor) intersect `set`.
fn any_color_in(ctx: &Ctx, iid: Iid, set: &[Color]) -> bool {
    ctx.game
        .effective_colors(ctx.registry, &iid)
        .iter()
        .any(|c| set.contains(c))
}

/// Every field Digimon (ANY player) that is Lv≤4 and one of the named colours — the delete candidates.
fn digimon_candidates(ctx: &Ctx) -> Vec<Iid> {
    let set = [Color::Red, Color::Green, Color::Purple, Color::White];
    ctx.all_digimons(Filter::any_digimon().max_level(4))
        .into_iter()
        .filter(|iid| any_color_in(ctx, iid.clone(), &set))
        .collect()
}

/// Every field Tamer instance (ANY player) whose CURRENT play cost is ≤3 and is one of the named
/// colours. `all_digimons` gates on `is_field_digimon`, so Tamers are scanned directly.
fn tamer_candidates(ctx: &Ctx) -> Vec<Iid> {
    let set = [Color::Blue, Color::Yellow, Color::Black, Color::White];
    let mut out: Vec<Iid> = Vec::new();
    for __seat in 0..2usize {
        for inst in ctx.game.battle(__seat) {
            let is_tamer_cost3 = top_card_def(ctx.game, ctx.registry, inst.iid())
                .is_some_and(|d| d.is_tamer() && d.is_play_cost_at_most(3));
            if is_tamer_cost3 && any_color_in(ctx, inst.iid(), &set) {
                out.push(inst.iid());
            }
        }
    }
    out
}

fn on_play_or_digivolving(ctx: &Ctx) -> RunResult {
    let mut ops: Vec<Op> = Vec::new();
    // "Delete 1 level 4 or lower red/green/purple/white Digimon."
    let dgm = digimon_candidates(ctx);
    if let Some(target) = ctx
        .pick_from_iids_prompt(dgm, 1, 1, &DIGIMON_PICK)?
        .first()
        .cloned()
    {
        ops.push(Op::Delete { iid: target });
    }
    if ops.is_empty() {
        then_delete_tamer(ctx)
    } else {
        Ok(Outcome::then_sequence(ops, |ctx, _| then_delete_tamer(ctx)))
    }
}

fn then_delete_tamer(ctx: &Ctx) -> RunResult {
    let tamers = tamer_candidates(ctx);
    Ok(
        match ctx
            .pick_from_iids_prompt(tamers, 1, 1, &TAMER_PICK)?
            .first()
        {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid: iid.clone() }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT18-080",
    name: "オボロモン",
    card_type: CardType::Digimon,
    colors: &[Color::Purple],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Purple],
        level: Some(4),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::UNDEAD],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0, 1],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[On Play] [When Digivolving]",
            "【登場時】【進化時】",
            "【登場時】【進化時】",
            "【登场时】【进化时】",
        )),
        text: PromptText::new(
            "[On Play] [When Digivolving] Delete 1 level 4 or lower red, green, purple or white Digimon. Then, delete 1 blue, yellow, black or white Tamer with a play cost of 3 or less.",
            "【登場時】【進化時】赤/緑/紫/白のLv.4以下のデジモン1体を消滅させる。その後、青/黄/黒/白の登場コスト3以下のテイマー1体を消滅させる。",
            "【登場時】【進化時】消滅1隻紅色/綠色/紫色/白色Lv.4以下的數碼寶貝。之後，消滅1隻藍色/黃色/黑色/白色登場消耗值3以下的馴獸師。",
            "【登场时】【进化时】消灭1只等级不高于Lv.4的红色/绿色/紫色/白色数码宝贝。此后，消灭1张登场费用不高于3的蓝色/黄色/黑色/白色驯兽师。",
        ),
    }],
    effects: &[
        Effect::new(
            When::OnPlay,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| on_play_or_digivolving(ctx),
            },
        ),
    ],
    // Inherited ＜Retaliation＞ — role-scoped grant; only a carrier with this card as a digivolution
    // card gains it (never Oboromon's own top).
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[Modifier::Keyword(Property::Retaliation)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static PURPLE4: CardDef = CardDef {
        number: "T-P4",
        name: "Purple4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static BLUE5: CardDef = CardDef {
        number: "T-B5",
        name: "Blue5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // A blue Tamer with play cost 2 (deletable by the "then" part).
    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BT",
        name: "Bluetamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(2),
        ..CardDef::EMPTY
    };
    // A red Tamer with play cost 4 (NOT deletable: wrong colour AND cost > 3).
    static RED_TAMER: CardDef = CardDef {
        number: "T-RT",
        name: "Redtamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.4 purple source for digivolving into Oboromon.
    static SRC: CardDef = CardDef {
        number: "T-SRC",
        name: "Srcmon",
        card_type: CardType::Digimon,
        colors: &[Color::Purple],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // Inherited ＜Retaliation＞ is a role-scoped grant (NOT a printed property on the top).
    #[test]
    fn inherited_grants_retaliation_to_carrier_only() {
        assert!(
            !CARD.properties.contains(&Property::Retaliation),
            "not a printed icon on the top"
        );
        let reg = Registry::new(vec![&CARD, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 30;
        // Oboromon buried under a Lv.6 carrier → the carrier (top) gains ＜Retaliation＞.
        g.players[0].battle.push(inst(1, &["BT18-080", "T-SRC"]));
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Retaliation),
            "carrier gains ＜Retaliation＞"
        );
    }

    // effect[0] [On Play]: same body as [When Digivolving], driven by a direct hand play.
    #[test]
    fn on_play_deletes_low_digimon_then_low_tamer() {
        let reg = Registry::new(vec![&CARD, &PURPLE4, &BLUE5, &BLUE_TAMER, &RED_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-080".into()];
        g.players[1].battle.push(inst(10, &["T-P4"])); // Lv.4 purple Digimon → deletable
        g.players[1].battle.push(inst(11, &["T-B5"])); // Lv.5 blue Digimon → NOT a Digimon candidate
        g.players[1].battle.push(inst(12, &["T-BT"])); // blue cost-2 Tamer → deletable
        g.players[1].battle.push(inst(13, &["T-RT"])); // red cost-4 Tamer → NOT deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&12) => {
                    assert!(
                        !e.game().players[1].battle.iter().any(|i| i.iid == 10),
                        "the first deletion completed before the Tamer choice"
                    );
                    e.answer_choice(Answer::Iids(vec![12]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 purple Digimon was deleted by [On Play]"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the ≤3-cost blue Tamer was deleted by [On Play]"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 blue Digimon survived"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 13),
            "the cost-4 red Tamer survived"
        );
    }

    // Regression: "a play cost of 3 or less" is the Tamer's CURRENT play cost (N2,
    // Q2647 — a `Modifier::PlayCost` on the instance folds in). A blue Tamer printed 2 under a +2
    // buff costs 4 NOW and is no longer a candidate. (The printed read still offered it.)
    #[test]
    fn tamer_candidate_is_judged_by_its_current_play_cost() {
        let reg = Registry::new(vec![&CARD, &BLUE_TAMER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 7;
        g.next_iid = 30;
        g.players[0].hand = vec!["BT18-080".into()];
        let mut tamer = inst(12, &["T-BT"]); // printed 2
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::PlayCost(2),
            crate::DurationData::Permanent,
        ));
        g.players[1].battle.push(tamer);
        let mut e = Engine::new(g, &reg);
        // No Digimon candidate and (NOW) no Tamer candidate: the play resolves with no question.
        act_scripted(&mut e, Action::PlayFromHand { player: 0, idx: 0 }, &[]);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 12),
            "the Tamer costs 2 + 2 = 4 NOW ⇒ not a candidate ⇒ survives"
        );
    }

    // [When Digivolving]: delete a Lv≤4 purple Digimon AND a ≤3-cost blue Tamer.
    #[test]
    fn deletes_low_digimon_then_low_tamer() {
        let reg = Registry::new(vec![&CARD, &PURPLE4, &BLUE5, &BLUE_TAMER, &RED_TAMER, &SRC]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 6;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle.push(inst(1, &["T-SRC"])); // the source to digivolve into Oboromon
        g.players[0].hand = vec!["BT18-080".into()];
        g.players[0].deck = vec!["T-SRC".into()]; // §8-1-3 draw
        g.players[1].battle.push(inst(10, &["T-P4"])); // Lv.4 purple Digimon → deletable
        g.players[1].battle.push(inst(11, &["T-B5"])); // Lv.5 blue Digimon → NOT a Digimon candidate
        g.players[1].battle.push(inst(12, &["T-BT"])); // blue cost-2 Tamer → deletable
        g.players[1].battle.push(inst(13, &["T-RT"])); // red cost-4 Tamer → NOT deletable
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = match e.decision().expect("d").kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&10) => {
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&12) => {
                    assert!(
                        !e.game().players[1].battle.iter().any(|i| i.iid == 10),
                        "the first deletion completed before the Tamer choice"
                    );
                    e.answer_choice(Answer::Iids(vec![12]))
                }
                // Resolve pending effects in queue order.
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "the Lv.4 purple Digimon was deleted"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 12),
            "the ≤3-cost blue Tamer was deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "the Lv.5 blue Digimon survived"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 13),
            "the cost-4 red Tamer survived"
        );
    }

    #[test]
    fn inherited_keyword_changes_engine_outcome() {
        crate::persistent_test_support::assert_inherited_keyword(&CARD, Property::Retaliation);
    }
}
