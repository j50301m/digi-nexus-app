//! BT8-023 Submarimon（サブマリモン） — Blue/Yellow Digimon, Lv.4, DP 4000, play cost 4, Armor Form, [Aquatic],
//! Free.
//! Digivolve: Blue Lv.3: Cost 3 / [Special Digivolution Condition] [Digivolve] 2 from [Armadillomon].
//! Effect: ＜Armor Purge＞ (When this Digimon would be deleted, you may trash the top card of this
//!         Digimon to prevent that deletion.)
//!         [When Digivolving] Trash the bottom digivolution card of 1 of your opponent's Digimon.
//!         Then, 1 of your opponent's Digimon with no digivolution cards gets -3000 DP for the turn.
//! Inherited: (none)
//! Security: (none)
//!
//! References: Q1713, §1-3-2, §15-8-3-7, §16-19, §2-3-1-2.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_023::DEBUFF_PROMPT;
use crate::decision::prompt::catalog::bt8_023::TRASH_PROMPT;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // Clause 1: trash the bottom digivolution card of 1 opponent Digimon (any; bare = no-op).
    let Some(t) = ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &TRASH_PROMPT)? else {
        // No opponent Digimon at all ⇒ clause 2 has no candidate either.
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashBottomDigivolution {
            iid: t,
            count: Declared::Fixed(1),
        }],
        |ctx, _applied| debuff_one_bare(ctx),
    ))
}

/// Clause 2 (Q1713: independent of clause 1): 1 opponent Digimon with NO digivolution cards —
/// read on the board as it stands when this step resolves — gets -3000 DP for the turn.
fn debuff_one_bare(ctx: &Ctx) -> RunResult {
    let cands = ctx.all_digimons(Filter::opponent_digimon().max_digivolution_cards(0));
    Ok(
        match ctx
            .pick_from_iids_prompt(cands, 1, 1, &DEBUFF_PROMPT)?
            .first()
        {
            Some(d) => Outcome::Sequence(vec![Op::ModifyDp {
                iid: d.clone(),
                delta: -3000,
                duration: Duration::ThisTurn,
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT8-023",
    name: "サブマリモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue, Color::Yellow],
    attribute: Attribute::Free,
    level: CardNumber::new(4),
    dp: CardNumber::new(4000),
    play_cost: CardNumber::new(4),
    form: Form::Armor,
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Blue],
            level: Some(3),
            cost: 3,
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
            colors: &[],
            level: None,
            cost: 2,
            traits: &[],
            trait_fragments: &[],
            name: None,
            name_exact: Some("アルマジモン"),
            under_name: None,
            prints_save: false,
            source_play_cost: None,
            in_text: None,
        },
    ],
    traits: &[crate::TypeTrait::AQUATIC],
    properties: &[Property::ArmorPurge],
    effect_texts: &[EffectText {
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
            "[When Digivolving] Trash the bottom digivolution card of 1 of your opponent's Digimon. Then, 1 of your opponent's Digimon with no digivolution cards gets -3000 DP for the turn.",
            "【進化時】相手のデジモン1体の進化元を、下から1枚破棄する。その後、このターンの間、進化元を持たない相手のデジモン1体をDP-3000。",
            "【進化時】從最下面廢除對方1隻數碼寶貝的進化元卡1張。之後，在這個回合，對方1隻未持有進化元的數碼寶貝的DP值-3000。",
            "【进化时】丢弃对方1只数码宝贝最下方的1张进化源。此后，本回合中，对方1只没有进化源的数码宝贝的DP-3000。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenDigivolving,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_digivolving(ctx),
        },
    )],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ARMADILLO: CardDef = CardDef {
        number: "T-ARM",
        name: "アルマジモン",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(2000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    // An opponent Lv.4 over a Lv.3 (1 digivolution card → trashing it bares the top).
    static OPP4: CardDef = CardDef {
        number: "T-O4",
        name: "Oppfour",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static OPP3: CardDef = CardDef {
        number: "T-O3",
        name: "Oppthree",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn when_digivolving_trashes_then_debuffs_the_bared_target() {
        // Digivolve Armadillomon (a [Armadillomon]) into Submarimon (cost 2). The opponent's Lv.4
        // (1 under-card) is stripped to 0, then chosen for the -3000 DP (the continuation reads the
        // post-trash board, where the freshly-bared target qualifies).
        let reg = Registry::new(vec![&CARD, &ARMADILLO, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ARM"])); // the [Armadillomon] source
        g.players[0].hand = vec!["BT8-023".into()];
        g.players[0].deck = vec!["T-ARM".into()]; // §8-1-3 draw
        g.players[1].battle.push(stack_of(2, &["T-O3", "T-O4"])); // Lv.4 over 1 under-card
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2])); // both picks target the same Lv.4
        }
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("survives");
        assert_eq!(
            opp.stack(),
            vec!["T-O4".to_string()],
            "bottom dig card trashed → bare"
        );
        // Effective DP = 6000 − 3000 = 3000 for the turn.
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            3000,
            "−3000 DP applied to the bared target"
        );
    }

    #[test]
    fn debuff_fires_even_with_no_dig_card_to_trash() {
        // Q1713: the opponent has only a bare Digimon (no digivolution cards). Clause 1 can target
        // it (trashes nothing); clause 2 still gives it -3000 DP.
        let reg = Registry::new(vec![&CARD, &ARMADILLO, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ARM"]));
        g.players[0].hand = vec!["BT8-023".into()];
        g.players[0].deck = vec!["T-ARM".into()];
        g.players[1].battle.push(stack_of(2, &["T-O3"])); // bare (no under-card)
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Iids(vec![2]));
        }
        let c = e.committed();
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            0,
            "bare opponent still gets −3000 DP (3000−3000)"
        );
    }

    // The clause-1 trash is BLOCKED (the target's stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so the target still has its under-card when clause
    // 2 resolves. The continuation reads the real board: the shielded Lv.4 is NOT offered as a
    // "no digivolution cards" candidate; only the genuinely bare Digimon is.
    #[test]
    fn blocked_trash_leaves_the_target_out_of_the_debuff_pool() {
        let reg = Registry::new(vec![&CARD, &ARMADILLO, &OPP4, &OPP3]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(stack_of(1, &["T-ARM"]));
        g.players[0].hand = vec!["BT8-023".into()];
        g.players[0].deck = vec!["T-ARM".into()];
        let mut shielded = stack_of(2, &["T-O3", "T-O4"]); // Lv.4 over 1 under-card
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].battle.push(stack_of(3, &["T-O3"])); // genuinely bare
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut debuff_options = None;
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 10 {
            guard += 1;
            let d = e.decision().expect("decision").clone();
            r = match d.kind.selection_kind().clone() {
                DecisionKind::ChooseDigimon { options, .. } if options.contains(&2) => {
                    e.answer_choice(Answer::Iids(vec![2])) // clause 1: trash the shielded Lv.4's card
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    debuff_options = Some(options.clone());
                    e.answer_choice(Answer::Iids(vec![options[0]]))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let shielded = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 2)
            .expect("survives");
        assert_eq!(
            shielded.stack().len(),
            2,
            "the trash was blocked — the under-card is still there"
        );
        // Clause 2 was auto-resolved (a single candidate) or asked with only the bare one.
        if let Some(opts) = debuff_options {
            assert_eq!(opts, vec![3], "only the genuinely bare Digimon is offered");
        }
        assert_eq!(
            crate::effective_dp(c, &reg, 3),
            0,
            "the bare Digimon took the −3000 (3000−3000)"
        );
        assert_eq!(
            crate::effective_dp(c, &reg, 2),
            6000,
            "the shielded Lv.4 (still 1 under-card) was NOT debuffed"
        );
    }
}
