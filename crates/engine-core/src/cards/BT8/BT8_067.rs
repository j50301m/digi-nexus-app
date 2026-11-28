//! BT8-067 MetalGreymon（メタルグレイモン） — digimon / black·red / Lv.5 / DP 8000 / play 8 / Ultimate / Virus / [Cyborg].
//! Digivolve: colors black·red; cost 4; level 4.
//! Effect: 【進化時】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。その後、DP3000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【自分のターン】このデジモンが特徴に「竜人型」か「マシーン型」を持つ間、このデジモンはアクティブ状態の相手のデジモンにもアタックできる。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt8_067::DEDIGIVOLVE_PICK;
use crate::decision::prompt::catalog::bt8_067::DELETE_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    // Step 1: ＜De-Digivolve 1＞ a chosen opponent Digimon (mandatory when a target exists).
    let Some(victim) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &DEDIGIVOLVE_PICK)?
    else {
        return delete_le_3000(ctx);
    };
    Ok(Outcome::then_sequence(
        vec![Op::DeDigivolve {
            iid: victim,
            max: 1,
        }],
        |ctx, _applied| delete_le_3000(ctx),
    ))
}

/// "Then, delete 1 of your opponent's Digimon with 3000 DP or less" — an independent choice, and
/// the DP is read AFTER the ＜De-Digivolve 1＞ (§15-8-3-7, §16-12), so a Digimon the peel brought
/// under the cap is a candidate and one whose peel was blocked is judged on the DP it kept.
fn delete_le_3000(ctx: &Ctx) -> RunResult {
    let Some(t) = ctx.pick_digimon_prompt(
        Filter::opponent_digimon()
            .max_dp(CardNumber::new(3000_i32).plus(ctx.dp_deletion_cap_bonus())),
        false,
        &DELETE_PICK,
    )?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Delete { iid: t }]))
}

/// Whether the carrier's CURRENT top card has [Dragonkin] OR [Machine] in its traits (§A7 view).
fn top_has_dragonkin_or_machine(pctx: &PersistentCtx) -> bool {
    let Some(inst) = pctx.this_instance() else {
        return false;
    };
    top_card_def(pctx.game, pctx.registry, inst.iid()).is_some_and(|d| {
        crate::card_query::catalog::bt8_067::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::bt8_067::TRAIT_EXACT_2.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT8-067",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Black, Color::Red],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(8000),
    play_cost: CardNumber::new(8),
    // "BlackRed 4 from Lv.4" — a Lv.4 source of EITHER colour (§8-1-2-1 OR), so two single-colour
    // lines (the ST10-04 convention; `digivolve_line_ok` ANDs a line's `colors`).
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Black],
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
    ],
    traits: &[crate::TypeTrait::CYBORG],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Digivolving]",
            "【進化時】",
            "【進化時】",
            "【进化时】",
        )),
        text: PromptText::new(
            "[When Digivolving] ＜De-Digivolve 1＞ 1 of your opponent's Digimon. (Trash 1 card from the top of one of your opponent's Digimon. If it has no digivolution cards, or becomes a level 3 Digimon, you can't trash any more cards.) Then, delete 1 of your opponent's Digimon with 3000 DP or less.",
            "【進化時】相手のデジモン1体を≪退化1≫（相手のデジモンに重ねられたカードを、上から1枚破棄する。進化元がなくなるか、Lv.3のデジモンになったらそれ以上破棄できない）する。その後、DP3000以下の相手のデジモン1体を消滅させる。",
            "【進化時】將對方1隻數碼寶貝《退化1》（從最上面開始廢除1張對方疊在數碼寶貝上的卡片。若進化元消失，或成為Lv.3的數碼寶貝就無法再廢除）。之後，消滅對方1隻DP值3000以下的數碼寶貝。",
            "【进化时】将对方的1只数码宝贝《退化1》（丢弃重叠在对方数码宝贝最上方的1张卡牌。若已无任何进化源，或数码宝贝达到Lv.3则不再丢弃）。此后，消灭对方1只DP不高于3000的数码宝贝。",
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
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: top_has_dragonkin_or_machine,
            grants: &[Modifier::AttackUnsuspended(AttackUnsuspendedScope::Any)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_TOP: CardDef = CardDef {
        number: "T-OPPT",
        name: "Opptop",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static OPP_UNDER: CardDef = CardDef {
        number: "T-OPPU",
        name: "Oppunder",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // A small (DP ≤ 3000) opponent Digimon — the delete target.
    static OPP_SMALL: CardDef = CardDef {
        number: "T-OPPS",
        name: "Oppsmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static BASE: CardDef = CardDef {
        number: "T-BASE",
        name: "Basemon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A [Dragonkin] Lv.6 top — enables the inherited AttackUnsuspended.
    static DRAGONKIN_TOP: CardDef = CardDef {
        number: "T-DRGN",
        name: "Dragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    // A non-Dragonkin/Machine Lv.6 top — no permission.
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Black],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        traits: &[crate::TypeTrait::CYBORG],
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    fn base_game() -> Game {
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 50;
        g
    }

    // A Lv.4 under-card at DP 3000 — peeling to it brings the host under the delete cap.
    static OPP_UNDER_SMALL: CardDef = CardDef {
        number: "T-OPPU3",
        name: "Oppundersmall",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };

    // The "Then" reads the DP the ＜De-Digivolve 1＞ left: the opponent's ONLY Digimon shows 7000 DP
    // until this effect's own peel exposes a 3000-DP card. Reverting the two-step split leaves the
    // delete pick reading the pre-peel DP, so nothing is offered.
    #[test]
    fn the_delete_sees_the_dp_its_own_peel_left() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP_TOP, &OPP_UNDER_SMALL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"], false));
        g.players[0].hand = vec!["BT8-067".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3];
        g.players[1]
            .battle
            .push(inst(10, &["T-OPPU3", "T-OPPT"], false));
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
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
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(digimon_picks, 2, "the peel pick, then the delete pick");
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the peel exposed a 3000-DP card, so the Then deleted it"
        );
    }

    // [When Digivolving]: ＜De-Digivolve 1＞ the opponent's stacked Digimon, then delete a DP-≤3000 one.
    #[test]
    fn when_digivolving_dedigivolves_then_deletes_le3000() {
        let reg = Registry::new(vec![&CARD, &BASE, &OPP_TOP, &OPP_UNDER, &OPP_SMALL]);
        let mut g = base_game();
        g.players[0].battle.push(inst(1, &["T-BASE"], false)); // digivolve source
        g.players[0].hand = vec!["BT8-067".into()];
        g.players[0].deck = vec!["T-BASE".into(); 3];
        g.players[1]
            .battle
            .push(inst(10, &["T-OPPU", "T-OPPT"], false)); // De-Digivolve target (has under)
        g.players[1].battle.push(inst(11, &["T-OPPS"], false)); // DP 3000 → delete target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            let d = e.decision().expect("decision");
            // Disambiguate the two ChooseDigimon picks by their per-card label.
            let is_dedigivolve = d
                .prompt
                .label
                .as_ref()
                .is_some_and(|p| p.en.contains("De-Digivolve"));
            let kind = d.kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } if is_dedigivolve => {
                    assert_eq!(
                        options,
                        vec![10, 11],
                        "De-Digivolve: §16-12 names no eligibility — both opponents are offered, \
                         and the sourceless one is marked rather than hidden"
                    );
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert!(
                        options.contains(&11) && !options.contains(&10),
                        "delete scope = DP ≤ 3000"
                    );
                    e.answer_choice(Answer::Iids(vec![11]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(false)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let opp = c.players[1]
            .battle
            .iter()
            .find(|i| i.iid == 10)
            .expect("still on field");
        assert_eq!(
            opp.stack_top().map(String::as_str),
            Some("T-OPPU"),
            "iid 10 de-digivolved"
        );
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 11),
            "the DP-3000 Digimon was deleted"
        );
    }

    // Inherited [Your Turn] AttackUnsuspended (BT5-017 idiom — drive a REAL attack): a [Dragonkin]-top
    // carrier (high DP) may attack an UNSUSPENDED opponent Digimon and delete it; that attack is legal
    // ONLY via this inherited permission.
    #[test]
    fn inherited_attacks_unsuspended_with_dragonkin_top() {
        let reg = Registry::new(vec![&CARD, &DRAGONKIN_TOP, &OPP_SMALL]);
        let mut g = base_game();
        g.turn = 0; // [Your Turn]
        // iid 1: a [Dragonkin] Lv.6 top (11000) over MetalGreymon — inherited box live + has the trait.
        let mut a = inst(1, &["BT8-067", "T-DRGN"], false);
        a.entered_turn = 0; // not summoning-sick
        g.players[0].battle.push(a);
        g.players[1].battle.push(inst(10, &["T-OPPS"], false)); // UNSUSPENDED 3000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "[Dragonkin] top → attacked & deleted the UNSUSPENDED foe (inherited AttackUnsuspended)"
        );
    }

    // Without [Dragonkin]/[Machine] on the carrier's top, the unsuspended attack is illegal (no-op).
    #[test]
    fn no_unsuspended_attack_without_trait() {
        let reg = Registry::new(vec![&CARD, &PLAIN_TOP, &OPP_SMALL]);
        let mut g = base_game();
        g.turn = 0;
        let mut a = inst(1, &["BT8-067", "T-PLN"], false); // a [Cyborg]-only top — no permission
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        g.players[1].battle.push(inst(10, &["T-OPPS"], false)); // unsuspended — untargetable
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10)
            }),
            StepResult::Idle,
            "no Dragonkin/Machine on the carrier → the unsuspended attack is illegal (no-op)"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the attack was illegal — the foe survives"
        );
    }
}
