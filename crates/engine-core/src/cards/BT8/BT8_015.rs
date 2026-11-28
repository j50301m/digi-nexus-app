//! BT8-015 Silphymon（シルフィーモン） — digimon / red·yellow / Lv.5 / DP 8000 / play 8 / Ultimate / Free / [Beastkin].
//! Digivolve: colors red·yellow; cost 4; level 4.
//! Effect: [特殊進化] 〔ジョグレス〕赤Lv.4+黄Lv.4から0 指定のデジモン2体を重ね、アクティブで進化する
//! 【進化時】このターンの間、相手のデジモン1体をDP-5000。その後、ジョグレス進化していたとき、DP5000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【アタック時】DP5000以下の相手のデジモン1体を消滅させる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_015::DELETE_PROMPT;
use crate::decision::prompt::catalog::bt8_015::DP_DOWN_PROMPT;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // (a) 1 opponent Digimon gets -5000 DP for the turn (mandatory if any target exists).
    let Some(iid) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DP_DOWN_PROMPT)?
    else {
        return dna_delete_le_5000(ctx);
    };
    let debuff = vec![Op::ModifyDp {
        iid,
        delta: -5000,
        duration: Duration::ThisTurn,
    }];
    // (b) The "Then" reads the board the debuff left, so the Digimon it just pushed to ≤5000 DP is
    // a legal delete target and one the debuff failed to reach is not.
    Ok(Outcome::then_sequence(debuff, |ctx, _applied| {
        dna_delete_le_5000(ctx)
    }))
}

/// "Then, when DNA digivolving, delete 1 of your opponent's Digimon with 5000 DP or less." The
/// DNA-only gate is on the event; the DP cap is read at processing time (§15-8-3-7).
fn dna_delete_le_5000(ctx: &Ctx) -> RunResult {
    if !matches!(ctx.event.clone(), Event::Digivolved { dna: true, .. }) {
        return Ok(Outcome::Nothing);
    }
    let Some(iid) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid }]))
}

fn inherited_when_attacking_delete(ctx: &Ctx) -> RunResult {
    let Some(target) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(5000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PROMPT,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: target }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT8-015",
    name: "シルフィーモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red, Color::Yellow],
    attribute: Attribute::Free,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 4,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: None,
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    dna: &[DnaReq {
        left: DnaSourceSpec {
            color: Some(Color::Red),
            level: Some(4),
        },
        right: DnaSourceSpec {
            color: Some(Color::Yellow),
            level: Some(4),
        },
        cost: 0,
    }],
    traits: &[crate::TypeTrait::BEASTKIN],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Delete 1 of your opponent's Digimon with 5000 DP or less.",
                "【アタック時】DP5000以下の相手のデジモン1体を消滅させる。",
                "【攻擊時】消滅對方1隻DP值5000以下的數碼寶貝。",
                "【攻击时】消灭对方1只DP不高于5000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[0],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Digivolving]",
                "【進化時】",
                "【進化時】",
                "【进化时】",
            )),
            text: PromptText::new(
                "[When Digivolving] 1 of your opponent's Digimon gets -5000 DP for the turn. Then, when DNA digivolving, delete 1 of your opponent's Digimon with 5000 DP or less.",
                "【進化時】このターンの間、相手のデジモン1体をDP-5000。その後、ジョグレス進化していたとき、DP5000以下の相手のデジモン1体を消滅させる。",
                "【進化時】此回合內，對方1隻數碼寶貝的DP值-5000。之後，進行合體進化時，消滅對方1隻DP值5000以下的數碼寶貝。",
                "【进化时】本回合中，对方1只数码宝贝的DP-5000。此后，当进行了合步进化时，消灭对方1只DP不高于5000的数码宝贝。",
            ),
        },
    ],
    effects: &[
        Effect::new(
            When::WhenDigivolving,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_digivolving(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_when_attacking_delete(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static RED4: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static YEL4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yel4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static FOE5000: CardDef = CardDef {
        number: "T-F5",
        name: "Foe5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000), // ≤ 5000 → deletable AND a valid -5000 target
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE8000: CardDef = CardDef {
        number: "T-F8",
        name: "Foe8mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000), // > 5000 → not a delete target (but a valid -5000 target)
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    // 6000 DP → -5000 leaves it ALIVE at 1000 (§17-1-3-1 doesn't rule-delete it, unlike a 5000-DP
    // foe that would drop to 0 DP and be deleted by rule — confounding the "delete branch skipped").
    static FOE6000: CardDef = CardDef {
        number: "T-F6",
        name: "Foe6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A carrier top to bury Silphymon (its [When Attacking] fires for the carrier).
    static CARRIER: CardDef = CardDef {
        number: "T-CAR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(10),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = 5;
        g.next_iid = 100;
        g
    }

    // DNA digivolve red Lv.4 + yellow Lv.4 into Silphymon: (a) -5000 on the 8000 foe (→ 3000), and
    // (b) the DNA-only branch deletes the 5000 foe.
    #[test]
    fn dna_digivolve_dp_down_then_delete() {
        let reg = Registry::new(vec![&CARD, &RED4, &YEL4, &FOE5000, &FOE8000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-R4"])); // DNA source A (red Lv.4)
        g.players[0].battle.push(inst(2, &["T-Y4"])); // DNA source B (yellow Lv.4)
        g.players[0].hand = vec!["BT8-015".into()];
        g.players[0].deck = vec!["T-R4".into()]; // §8-2-3 draw
        g.players[1].battle.push(inst(10, &["T-F5"])); // 5000 → the delete target
        g.players[1].battle.push(inst(11, &["T-F8"])); // 8000 → the -5000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        while r == StepResult::AwaitDecision {
            let d = e.decision().expect("decision");
            // Both windows can offer the same iids once the debuff lands, so disambiguate by the
            // per-card prompt rather than by the option list.
            let is_debuff = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|l| l.en == DP_DOWN_PROMPT.en);
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { .. } if is_debuff => {
                    e.answer_choice(Answer::Iids(vec![11])) // -5000 onto the 8000 foe
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    // The "Then" reads the board the -5000 left, so the 8000 foe it just pushed to
                    // 3000 is a delete candidate too (§15-8-3-7).
                    assert_eq!(
                        options,
                        vec![10, 11],
                        "the delete pick sees the DP the debuff really left"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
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
            "the 5000 foe was deleted (DNA)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 11),
            3000,
            "the 8000 foe got -5000 → 3000"
        );
    }

    // A NORMAL (non-DNA) digivolve into Silphymon does ONLY the -5000; the delete branch is skipped.
    // Use a 6000-DP foe so -5000 → 1000 keeps it ALIVE (a 5000-DP foe would drop to 0 DP and be
    // deleted by §17-1-3-1 rule, masking whether the DNA-only delete branch ran).
    #[test]
    fn normal_digivolve_only_dp_down() {
        let reg = Registry::new(vec![&CARD, &RED4, &FOE6000]);
        let mut g = base_game();
        // A red Lv.4 source; digivolve Silphymon onto it the standard way (the printed Lv.4 line).
        g.players[0].battle.push(inst(1, &["T-R4"]));
        g.players[0].hand = vec!["BT8-015".into()];
        g.players[0].deck = vec!["T-R4".into()];
        g.players[1].battle.push(inst(10, &["T-F6"])); // 6000
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut pick_count = 0;
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => {
                    pick_count += 1;
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        // Only ONE Digimon pick (the -5000) — the DNA-only delete branch never ran.
        assert_eq!(
            pick_count, 1,
            "a normal digivolve raises only the -5000 pick"
        );
        let c = e.committed();
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 10),
            "the foe was NOT deleted (non-DNA)"
        );
        assert_eq!(crate::effective_dp(c, &reg, 10), 1000, "6000 − 5000 = 1000");
    }

    // The "Then" runs on the board the -5000 left: a foe pushed under the cap by this effect's own
    // first half is the ONLY delete candidate. Reverting the two-step split leaves the delete pick
    // reading the pre-debuff DP, so nothing is offered and the foe survives.
    #[test]
    fn the_delete_sees_the_dp_its_own_debuff_left() {
        let reg = Registry::new(vec![&CARD, &RED4, &YEL4, &FOE6000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-R4"]));
        g.players[0].battle.push(inst(2, &["T-Y4"]));
        g.players[0].hand = vec!["BT8-015".into()];
        g.players[0].deck = vec!["T-R4".into()];
        // The opponent's ONLY Digimon: 6000 DP, above the cap until this effect's own -5000 lands.
        g.players[1].battle.push(inst(10, &["T-F6"]));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::DnaDigivolve {
            player: 0,
            hand_idx: 0,
            sources: [1, 2],
        });
        let mut digimon_picks = 0;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    digimon_picks += 1;
                    assert_eq!(options, vec![10]);
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(digimon_picks, 2, "the debuff pick, then the delete pick");
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "6000 − 5000 = 1000 ≤ 5000, so the Then deleted it"
        );
    }

    // inherited [When Attacking]: a carrier over Silphymon attacks the player → delete a ≤5000 foe.
    #[test]
    fn inherited_when_attacking_deletes_le5000() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE5000, &FOE8000]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["BT8-015", "T-CAR"])); // carrier over Silphymon
        g.players[1].battle.push(inst(10, &["T-F5"])); // 5000 → deletable
        g.players[1].battle.push(inst(11, &["T-F8"])); // 8000 → not a target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤5000 foe is a target");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the 5000 foe deleted"
        );
    }
}
