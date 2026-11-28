//! BT5-032 Hexeblaumon（ヘクセブラウモン） — Blue Digimon, Lv.6, DP 11000, play cost 12, Mega, [Magic Knight], Data.
//! Digivolve: Blue Lv.5: Cost 3.
//! Effect: [When Attacking] Trash up to 2 digivolution cards from the bottom of 1 of your opponent's
//!         Digimon. Then, if your opponent has a Digimon with no digivolution cards in play, this
//!         Digimon gains ＜Jamming＞ (This Digimon can't be deleted in battles against Security
//!         Digimon) for the turn.
//!         [All Turns] Your opponent's Digimon with no digivolution cards can't attack or block.
//! Inherited: (none)
//! Security: (none)
//!
//! Q&A references: Q1310, Q1312.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt5_032::TRASH_PICK;

fn no_digivolution_cards(def: &FieldCard<'_>, inst: crate::CardInstanceRead<'_>) -> bool {
    def.is_digimon() && inst.digivolution_len() == 0
}

fn when_attacking(ctx: &Ctx) -> RunResult {
    let Some(self_iid) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    let opp_iids = ctx.all_digimons(Filter::opponent_digimon());
    if opp_iids.is_empty() {
        return Ok(Outcome::Nothing);
    }
    let Some(target) = ctx
        .pick_from_iids_prompt(opp_iids, 1, 1, &TRASH_PICK)?
        .into_iter()
        .next()
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::then_sequence(
        vec![Op::TrashBottomDigivolution {
            iid: target,
            count: Declared::UpTo(2),
        }],
        move |ctx, _applied| jamming_if_opponent_has_bare(ctx, self_iid),
    ))
}

/// "Then, if your opponent has a Digimon with no digivolution cards in play, this Digimon gains
/// ＜Jamming＞ for the turn" — read on the board as it stands when this step resolves (Q1310).
fn jamming_if_opponent_has_bare(ctx: &Ctx, self_iid: Iid) -> RunResult {
    let any_bare = !ctx
        .all_digimons(Filter::opponent_digimon().max_digivolution_cards(0))
        .is_empty();
    Ok(if any_bare {
        Outcome::Sequence(vec![Op::GrantKeyword {
            targets: vec![self_iid],
            keyword: Kw::Jamming,
            duration: Duration::ThisTurn,
        }])
    } else {
        Outcome::Nothing
    })
}

pub static CARD: CardDef = CardDef {
    number: "BT5-032",
    name: "ヘクセブラウモン",
    card_type: CardType::Digimon,
    colors: &[Color::Blue],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Blue],
        level: Some(5),
        cost: 3,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[crate::TypeTrait::MAGIC_KNIGHT],
    effect_texts: &[EffectText {
        passive: &[],
        id: "main-1",
        registrations: &[0],
        section: EffectSection::Main,
        heading: Some(PromptText::new(
            "[When Attacking]",
            "【アタック時】",
            "【攻擊時】",
            "【攻击时】",
        )),
        text: PromptText::new(
            "[When Attacking] Trash up to 2 digivolution cards from the bottom of 1 of your opponent's Digimon. Then, if your opponent has a Digimon with no digivolution cards in play, this Digimon gains ＜Jamming＞ (This Digimon can't be deleted in battles against Security Digimon) for the turn.",
            "【アタック時】相手のデジモン1体の進化元を、下から2枚まで破棄する。その後、進化元を持たない相手のデジモンがいるとき、このターンの間、このデジモンは≪ジャミング≫（このデジモンはセキュリティデジモンとのバトルでは消滅しない）を得る。",
            "【攻擊時】從最下面廢除對方1隻數碼寶貝的進化元至多2張。之後，場上存在對方未持有進化元的數碼寶貝時，在這個回合，此數碼寶貝獲得《干擾》（此數碼寶貝與安全區數碼寶貝對戰不會消滅）。",
            "【攻击时】丢弃对方1只数码宝贝最下方的最多2张进化源。此后，当对方场上存在没有进化源的数码宝贝时，本回合中，此数码宝贝获得《干扰》（此数码宝贝在与安防数码宝贝的战斗中不会被消灭）效果。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(no_digivolution_cards),
        turn: TurnScope::Always,
        apply: PersistentApply::Conditional {
            condition: |_| true,
            grants: &[
                Modifier::Restrict(Restriction::Attack),
                Modifier::Restrict(Restriction::Block),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static OPP_TOP: CardDef = CardDef {
        number: "T-OPP",
        name: "Oppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static UNDER: CardDef = CardDef {
        number: "T-U",
        name: "Undermon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    fn stack(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // [When Attacking]: trash 2 bottom digivolution cards of an opponent with exactly 2 → it ends at
    // 0, so Hexeblaumon gains ＜Jamming＞ for the turn (Q1310).
    #[test]
    fn trash_creating_zero_grants_jamming() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(stack(1, &["BT5-032"]));
        // Opponent over 2 digivolution cards → trimming 2 leaves 0.
        g.players[1].battle.push(stack(5, &["T-U", "T-U", "T-OPP"]));
        g.players[1].security = vec!["T-OPP".into()];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        // iid 5 trimmed to top only.
        let t = c.players[1].battle.iter().find(|i| i.iid == 5).unwrap();
        assert_eq!(
            t.stack(),
            vec!["T-OPP".to_string()],
            "2 bottom digivolution cards trashed"
        );
        assert!(
            crate::has_keyword(c, &reg, 1, Property::Jamming),
            "Jamming granted (opp now 0-digivolution)"
        );
    }

    // The trash is BLOCKED (the target's stacked cards can't be trashed by the
    // opponent's effects — BT21-060 / Q4563), so it keeps its 2 digivolution cards and the
    // opponent has NO bare Digimon when the "Then" clause resolves — no ＜Jamming＞. (A guess that
    // the ≤2-card target "ends at 0" would have granted it.)
    #[test]
    fn blocked_trash_leaves_no_bare_opponent_so_no_jamming() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &UNDER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(stack(1, &["BT5-032"]));
        let mut shielded = stack(5, &["T-U", "T-U", "T-OPP"]);
        shielded.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::DigivolutionTrashByEffects),
            crate::DurationData::ThisTurn,
        ));
        g.players[1].battle.push(shielded);
        g.players[1].security = vec!["T-OPP".into()];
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
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![5])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert_eq!(r, StepResult::Idle);
        let c = e.committed();
        let t = c.players[1].battle.iter().find(|i| i.iid == 5).unwrap();
        assert_eq!(
            t.stack().len(),
            3,
            "the trash was blocked — both digivolution cards remain"
        );
        assert!(
            !crate::has_keyword(c, &reg, 1, Property::Jamming),
            "no bare opponent Digimon ⇒ no ＜Jamming＞"
        );
    }

    // [All Turns]: an opponent Digimon with no digivolution cards can't attack — it has both Restrict
    // modifiers.
    #[test]
    fn no_digivolution_opponent_restricted() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP]);
        let mut g = Game::new();
        g.turn = 1; // opponent's turn (so they'd want to attack)
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(stack(1, &["BT5-032"]));
        g.players[1].battle.push(stack(5, &["T-OPP"])); // no digivolution cards
        let mods = crate::collect_modifiers(&g, &reg, 5);
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "can't attack"
        );
        assert!(
            mods.contains(&Modifier::Restrict(Restriction::Block)),
            "can't block"
        );
    }

    // An opponent Digimon WITH a digivolution card is NOT restricted (continuous, re-evaluated).
    #[test]
    fn opponent_with_digivolution_not_restricted() {
        let reg = Registry::new(vec![&CARD, &OPP_TOP, &UNDER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 0;
        g.players[0].battle.push(stack(1, &["BT5-032"]));
        g.players[1].battle.push(stack(5, &["T-U", "T-OPP"])); // 1 digivolution card
        let mods = crate::collect_modifiers(&g, &reg, 5);
        assert!(
            !mods.contains(&Modifier::Restrict(Restriction::Attack)),
            "has a digivolution card → free"
        );
    }
}
