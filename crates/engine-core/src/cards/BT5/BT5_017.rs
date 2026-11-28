//! BT5-017 ZeigGreymon（ジークグレイモン） — Red Digimon, Lv.6, DP 11000, play cost 12, Mega, [Cyborg], Virus.
//! Digivolve: Red Lv.5: Cost 3.
//! Effect: [When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more
//!         memory.)
//! Inherited: [Your Turn] When this Digimon attacks with ＜Blitz＞, it can also attack your
//!            opponent's unsuspended Digimon.
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(me) = ctx.self_iid.clone() else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::Blitz { attacker: me }]))
}

pub static CARD: CardDef = CardDef {
    blitz_effects: &[0],
    number: "BT5-017",
    name: "ジークグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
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
            "[When Digivolving] ＜Blitz＞ (This Digimon can attack when your opponent has 1 or more memory.)",
            "【進化時】≪進撃≫（メモリーが相手側の1以上のとき、このデジモンはアタックできる）",
            "【進化時】《進擊》（記憶體在對方的1以上時，此數碼寶貝可進行攻擊）",
            "【进化时】《进击》（当内存值为对方的1或更多时，此数码宝贝可以进行攻击）",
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
            condition: |_| true,
            grants: &[Modifier::BlitzAttackUnsuspended],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE5: CardDef = CardDef {
        number: "T-BASE5",
        name: "Base5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(8000),
        play_cost: CardNumber::new(8),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    // A Lv.7 top WITH ＜Blitz＞ over ZeigGreymon — exercises the inherited "carrier has Blitz" branch.
    static BLITZ_TOP7: CardDef = CardDef {
        number: "T-BTOP7",
        name: "BlitzTop7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(15),
        properties: &[Property::Blitz],
        ..CardDef::EMPTY
    };
    // A Lv.7 top WITHOUT Blitz over ZeigGreymon — for the inherited "no Blitz ⇒ no permission" case.
    static TOP7: CardDef = CardDef {
        number: "T-TOP7",
        name: "Top7mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(7),
        dp: CardNumber::new(14000),
        play_cost: CardNumber::new(15),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // The printed processing effect remains held on positive memory.
    #[test]
    fn digivolving_keeps_the_printed_blitz_effect() {
        let reg = Registry::new(vec![&CARD, &BASE5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 5;
        g.players[0].battle.push(inst(1, &["T-BASE5"]));
        g.players[0].hand = vec!["BT5-017".into()];
        g.players[0].deck = vec!["T-BASE5".into()];
        let mut e = Engine::new(g, &reg);
        let r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        let r = if r == StepResult::AwaitDecision {
            e.answer_choice(Answer::Number(0))
        } else {
            r
        };
        assert_eq!(r, StepResult::Idle);
        assert!(
            crate::has_keyword(e.committed(), &reg, 1, Property::Blitz),
            "the printed Blitz effect remains held"
        );
    }

    // Possession alone does not activate the inherited declaration permission.
    #[test]
    fn holding_blitz_does_not_allow_an_ordinary_active_target() {
        let reg = Registry::new(vec![&CARD, &BLITZ_TOP7, &FOE]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.phase = Phase::Main;
        g.turn_count = 2;
        // A Blitz-carrying Lv.7 top OVER ZeigGreymon (so ZeigGreymon's inherited box is live + the
        // carrier has ＜Blitz＞). On the field since an earlier turn (no summoning sickness).
        let mut a = inst(1, &["BT5-017", "T-BTOP7"]);
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        g.players[1].battle.push(inst(10, &["T-FOE"])); // UNSUSPENDED 4000 target
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "ordinary attack refused despite holding Blitz"
        );
    }

    // A granted keyword is still not a Blitz declaration.
    static BLITZ_GRANTER: CardDef = CardDef {
        number: "T-BGRANT",
        name: "BlitzGrantmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(1000),
        play_cost: CardNumber::new(1),
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::YourAll,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| vec![Modifier::Keyword(Property::Blitz)]),
        }],
        ..CardDef::EMPTY
    };

    #[test]
    fn granted_blitz_does_not_allow_an_ordinary_active_target() {
        let reg = Registry::new(vec![&CARD, &TOP7, &FOE, &BLITZ_GRANTER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // A Blitz-LESS Lv.7 top over ZeigGreymon; the granter beside it hands the carrier ＜Blitz＞.
        let mut a = inst(1, &["BT5-017", "T-TOP7"]);
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        g.players[0].battle.push(inst(2, &["T-BGRANT"]));
        g.players[1].battle.push(inst(10, &["T-FOE"])); // UNSUSPENDED 4000 target
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Blitz),
            "the persistent grant gives the carrier ＜Blitz＞"
        );
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "ordinary attack refused despite granted Blitz"
        );
    }

    // §15-15-5: the read goes through the dormancy gate. A carrier unaffected by the
    // opponent's effects is NOT considered to have a ＜Blitz＞ the opponent's Digimon effect landed
    // on it as a `Keyword` buff (the legacy buff walk counted it) — no permission, the
    // unsuspended attack is illegal — and has it the moment the immunity lapses (Q6276).
    #[test]
    fn dormant_buff_blitz_under_immunity_grants_no_permission() {
        let reg = Registry::new(vec![&CARD, &TOP7, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        let mut a = inst(1, &["BT5-017", "T-TOP7"]);
        a.entered_turn = 0;
        a.buffs_mut().push(Buff::rule(
            BuffKind::Immune(Immunity::OpponentAllEffects),
            crate::DurationData::Permanent,
        ));
        a.buffs_mut().push(Buff::from_effect(
            BuffKind::Keyword(Kw::Blitz),
            crate::DurationData::ThisTurn,
            Some(EffectProvenance {
                source_iid: None,
                granter: 1,
                source_types: EffectTypeSet::of(EffectType::Digimon),
            }),
        ));
        g.players[0].battle.push(a);
        g.players[1].battle.push(inst(10, &["T-FOE"])); // unsuspended — untargetable
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Blitz),
            "a ＜Blitz＞ it is unaffected by is not one it has"
        );
        let mut lapsed = g.clone();
        lapsed.players[0].battle[0]
            .buffs_mut()
            .retain(|b| !matches!(b.kind, BuffKind::Immune(_)));
        assert!(
            crate::has_keyword(&lapsed, &reg, 1, Property::Blitz),
            "Q6276: the same landed buff is live the moment the immunity is gone"
        );
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10)
            }),
            StepResult::Idle,
            "dormant ＜Blitz＞ → no permission → the unsuspended attack is illegal (no-op)"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "attack was illegal"
        );
    }

    // Without ＜Blitz＞ on the carrier, the inherited permission is absent → can't attack unsuspended.
    #[test]
    fn no_permission_without_blitz() {
        let reg = Registry::new(vec![&CARD, &TOP7, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        // ZeigGreymon as a digivolution card under a Blitz-less Lv.7 top (the inherited box is live,
        // but the CARRIER has no ＜Blitz＞ → no AttackUnsuspended).
        let mut a = inst(1, &["BT5-017", "T-TOP7"]);
        a.entered_turn = 0;
        g.players[0].battle.push(a);
        g.players[1].battle.push(inst(10, &["T-FOE"])); // unsuspended — untargetable
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Digimon(10)
            }),
            StepResult::Idle,
            "no Blitz on the carrier → the unsuspended attack is illegal (no-op)"
        );
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "attack was illegal"
        );
    }
}
