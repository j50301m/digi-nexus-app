//! BT10-042 Venusmon（ウェヌスモン） — Yellow Digimon, Lv.6, DP 12000, play cost 13, Mega, [Shaman]/[Olympos XII],
//! Vaccine.
//! Digivolve: Yellow Lv.5: Cost 4.
//! Effect: [When Digivolving] All of your opponent's Digimon gain ＜Security Attack -1＞ until the end
//!         of your opponent's turn. (This Digimon checks 1 fewer security cards.)
//!         [Opponent's Turn] All of your opponent's Digimon with ＜Security Attack＞ can't attack this
//!         Digimon and can't activate [When Attacking] and [When Digivolving] effects.
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    Ok(Outcome::Sequence(vec![Op::AddTimedAura {
        suspended: None,
        recipient: None,
        controller: ctx.controller,
        dp: 0,
        keyword: Some(Kw::SecurityAttack(-1)),
        requires_keyword: None,
        attack_unsuspended_scope: None,
        restriction: None,
        immunity: None,
        max_digivolution_cards: None,
        min_level: None,
        max_level: None,
        required_trait: None,
        effect: None,
        side: AuraSide::Opponent,
        duration: until_their_turn_end(ctx),
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT10-042",
    name: "ウェヌスモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(12000),
    play_cost: CardNumber::new(13),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 4,
        ..DigivolveReq::EMPTY
    }],
    traits: &[crate::TypeTrait::SHAMAN, crate::TypeTrait::OLYMPOS_XII],
    cant_be_attacked_by_security_attacker: Some(TurnScope::OpponentTurn),
    effect_texts: &[
        EffectText {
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
                "[When Digivolving] All of your opponent's Digimon gain ＜Security Attack -1＞ until the end of your opponent's turn. (This Digimon checks 1 fewer security cards.)",
                "【進化時】次の相手のターン終了まで、相手のデジモン全てに≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
                "【進化時】在下一個對方回合結束前，造成對方全體數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。",
                "【进化时】直到下个对方的回合结束为止，给与对方的所有数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
            ),
        },
        EffectText {
            passive: &[
                PassiveEffectRef::SecurityAttackerRestriction(0),
                PassiveEffectRef::Persistent(0),
            ],
            id: "upper-review2",
            registrations: &[],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[Opponent's Turn]",
                "【相手のターン】",
                "【對方回合】",
                "【对方的回合】",
            )),
            text: PromptText::new(
                "[Opponent's Turn] All of your opponent's Digimon with ＜Security Attack＞ can't attack this Digimon and can't activate [When Attacking] and [When Digivolving] effects.",
                "【相手のターン】≪セキュリティアタック≫を持つ相手のデジモン全てはこのデジモンにアタックできず、【アタック時】効果と【進化時】効果は発揮しない。",
                "【對方回合】對方全數持有《安全區攻擊》的數碼寶貝無法攻擊此數碼寶貝，不會發揮【攻擊時】效果和【進化時】效果。",
                "【对方的回合】对方所有拥有《安防攻击》效果的数码宝贝都无法攻击此数码宝贝，不发动【攻击时】效果和【进化时】效果。",
            ),
        },
    ],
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
        active_at: ActiveAt::Top,
        scope: Scope::OpponentInstanceMatching(|_, _| true),
        turn: TurnScope::OpponentTurn,
        apply: PersistentApply::RecipientConditional {
            condition: |ctx| {
                ctx.self_iid
                    .clone()
                    .as_ref()
                    .is_some_and(|iid| ctx.has_security_attack(iid))
            },
            grants: &[
                NonKeywordModifier::Restrict(Restriction::WhenAttackingEffects),
                NonKeywordModifier::Restrict(Restriction::WhenDigivolvingEffects),
            ],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SRC5: CardDef = CardDef {
        number: "T-SRC5",
        name: "Src5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(9),
        ..CardDef::EMPTY
    };
    // An opponent attacker WITH printed ＜Security Attack +1＞ and a [When Attacking] draw canary.
    static SECA_ATTACKER: CardDef = CardDef {
        number: "T-SECA",
        name: "SecAmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        properties: &[Property::SecurityAttack(1)],
        effects: &[Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| {
                    Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                        player: ctx.controller,
                        n: 1,
                    }]))
                },
            },
        )],
        ..CardDef::EMPTY
    };
    // The [When Attacking] draw canary shared by the fixtures — the SECOND half's
    // observable: it fires iff `Restriction::WhenAttackingEffects` is NOT applying.
    static DRAW_CANARY: &[Effect] = &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| {
                Ok(crate::OutcomeData::Sequence(vec![crate::OpData::Draw {
                    player: ctx.controller,
                    n: 1,
                }]))
            },
        },
    )];
    // A ＜Sec A.＞ attacker that "isn't affected by the effects of your opponent's Digimon".
    static SECA_IMMUNE_DIGIMON: CardDef = CardDef {
        number: "T-SECAID",
        name: "SecAImmunemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        properties: &[Property::SecurityAttack(1)],
        effects: DRAW_CANARY,
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentDigimonEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };
    // Discriminator: the SAME shape, but immune only to opponent OPTION effects. Venusmon
    // is a Digimon, so this attacker stays barred — the gate must read the SOURCE's card type, not
    // just "has some immunity".
    static SECA_IMMUNE_OPTION: CardDef = CardDef {
        number: "T-SECAIO",
        name: "SecAOptImmunemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        properties: &[Property::SecurityAttack(1)],
        effects: DRAW_CANARY,
        persistent: &[Persistent {
            active_at: ActiveAt::Top,
            scope: Scope::This,
            turn: TurnScope::Always,
            apply: PersistentApply::DpAndKeyword(|_| {
                vec![Modifier::Immune(Immunity::OpponentOptionEffects)]
            }),
        }],
        ..CardDef::EMPTY
    };
    static PLAIN_ATTACKER: CardDef = CardDef {
        number: "T-PLNA",
        name: "Plainamon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(9000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: all opponent Digimon gain ＜Security Attack -1＞.
    #[test]
    fn when_digivolving_mass_sec_minus_one() {
        let reg = Registry::new(vec![&CARD, &SRC5, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.memory = 8;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-SRC5"], false)];
        g.players[0].hand = vec!["BT10-042".into()];
        g.players[0].deck = vec!["T-FOE".into()]; // §8-1-3 draw
        g.players[1].battle = vec![inst(20, &["T-FOE"], false), inst(21, &["T-FOE"], false)];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        for iid in [20, 21] {
            assert!(
                crate::has_keyword(c, &reg, iid, Property::SecurityAttack(-1)),
                "every opponent Digimon got ＜Security Attack -1＞"
            );
        }
    }

    // M11 target legality: a ＜Sec A.＞ opponent Digimon can't declare an attack against Venusmon.
    #[test]
    fn security_attacker_cant_attack_venusmon() {
        let reg = Registry::new(vec![&CARD, &SECA_ATTACKER]);
        let mut g = Game::new();
        g.turn = 1; // p1 is the turn player (so it's p0's "Opponent's Turn")
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 50;
        let mut v = inst(1, &["BT10-042"], true); // suspended so it's a normal §11-2-7-1 target
        v.suspended = true;
        g.players[0].battle.push(v);
        g.players[1].battle.push(inst(2, &["T-SECA"], false));
        assert!(
            !crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Digimon(1),
                }),
            "a ＜Security Attack＞ Digimon can't declare an attack against Venusmon"
        );
    }

    // M11 control: a non-＜Sec A.＞ opponent Digimon CAN attack Venusmon.
    #[test]
    fn non_security_attacker_can_attack_venusmon() {
        let reg = Registry::new(vec![&CARD, &PLAIN_ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-042"], true));
        g.players[1].battle.push(inst(2, &["T-PLNA"], false));
        assert!(
            crate::legal_actions(&g, &reg)
                .expect("board query settles")
                .contains(&Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Digimon(1),
                }),
            "a non-＜Security Attack＞ Digimon CAN attack Venusmon"
        );
    }

    // M11: the ＜Sec A.＞ attacker's [When Attacking] is suppressed by the aura.
    #[test]
    fn security_attacker_when_attacking_suppressed() {
        let reg = Registry::new(vec![&CARD, &SECA_ATTACKER]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-042"], false));
        g.players[0].security = vec!["T-SECA".into()]; // absorb the attack
        g.players[1].battle.push(inst(2, &["T-SECA"], false));
        g.players[1].deck = vec!["T-SECA".into(); 3];
        let deck_before = 3;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(
            deck_before,
            e.committed().players[1].deck.len(),
            "the ＜Sec A.＞ attacker's [When Attacking] draw was suppressed"
        );
    }

    // ── : the two halves of the one printed sentence answer to the SAME immunity ──
    //
    // Both probes put `attacker` (p1, the turn player) opposite Venusmon (p0) — the
    // `[Opponent's Turn]` window — and differ only in which half they observe.

    /// FIRST half: may `attacker` declare an attack against Venusmon (a legal §11-2-7-1 target —
    /// suspended, on the opponent's board)?
    fn can_declare_on_venusmon(attacker: &'static CardDef) -> bool {
        let reg = Registry::new(vec![&CARD, attacker]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-042"], true));
        g.players[1].battle.push(inst(2, &[attacker.number], false));
        crate::legal_actions(&g, &reg)
            .expect("board query settles")
            .contains(&Action::Attack {
                attacker: 2,
                target: crate::AttackTargetData::Digimon(1),
            })
    }

    /// SECOND half: does `attacker`'s [When Attacking] draw resolve? Declared against the PLAYER,
    /// so this probe stays readable whatever the first half answers.
    fn when_attacking_fired(attacker: &'static CardDef) -> bool {
        let reg = Registry::new(vec![&CARD, attacker]);
        let mut g = Game::new();
        g.turn = 1;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.memory = -5;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT10-042"], false));
        g.players[0].security = vec![attacker.number.into()]; // absorb the attack
        g.players[1].battle.push(inst(2, &[attacker.number], false));
        g.players[1].deck = vec![attacker.number.into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 2,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 30 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        e.committed().players[1].deck.len() < 3
    }

    // Q1963 packages both prohibitions as one thing the opponent's Digimon "are affected by", and
    // Q4303's "isn't affected by [...] effects" prevents exactly that — so an attacker immune to
    // opponent DIGIMON effects is released from both halves at once, and a plain ＜Sec A.＞ attacker
    // from neither. The 2×2 is the point: half a fix (the state) fails a diagonal.
    #[test]
    fn immunity_to_opponent_digimon_effects_releases_both_halves() {
        assert_eq!(
            (
                can_declare_on_venusmon(&SECA_IMMUNE_DIGIMON),
                when_attacking_fired(&SECA_IMMUNE_DIGIMON)
            ),
            (true, true),
            "an immune ＜Sec A.＞ attacker may declare on Venusmon AND keep its [When Attacking]"
        );
        assert_eq!(
            (
                can_declare_on_venusmon(&SECA_ATTACKER),
                when_attacking_fired(&SECA_ATTACKER)
            ),
            (false, false),
            "without the immunity BOTH halves still bite"
        );
    }

    // The immunity's SOURCE criterion is load-bearing: Venusmon is a Digimon, so an attacker immune
    // only to opponent OPTION effects is barred exactly as an unprotected one is. Guards against a
    // fix that asks "does the attacker carry any immunity?" instead of asking the real question.
    #[test]
    fn immunity_to_option_effects_does_not_release_either_half() {
        assert_eq!(
            (
                can_declare_on_venusmon(&SECA_IMMUNE_OPTION),
                when_attacking_fired(&SECA_IMMUNE_OPTION)
            ),
            (false, false),
            "immunity to opponent OPTION effects says nothing about a Digimon's effect"
        );
    }

    // REAL CARDS ONLY — the synthetic fixtures above prove the gate; this proves the
    // pool can build the board today. No single published card both carries the immunity and
    // gains ＜Security Attack＞, but the two halves never had to come from one card:
    //   defender  BT10-042 Venusmon   — the only card in the pool printing the flag
    //   attacker  EX5-074 Fanglongmon — "[All Turns] This Digimon isn't affected by the effects of
    //                                   your opponent's Digimon." (unconditional, printed)
    //   granter   BT1-017 Birdramon   — "[On Play] 1 of your Digimon gains ＜Security Attack +1＞
    //                                   for the turn." (unqualified: any friendly Digimon)
    // BT1-017 rather than the EX2-066 / ST7-11 Options that print the same unqualified grant:
    // those are Red, and §4-22's colour requirement (`option_color_ok`) would need a fourth card
    // on this mono-Yellow board purely as scaffolding. Playing a Digimon has no colour gate, so
    // BT1-017 is the same grant with one less moving part.
    #[test]
    fn real_cards_immune_attacker_granted_security_attack_may_attack_venusmon() {
        let reg = crate::card_registry();
        let mut g = Game::new();
        g.turn = 1; // p1 is the turn player => p0's `[Opponent's Turn]`
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = -5; // p0-signed: p1 holds 5, enough for BT1-017's cost 4 without ending the turn
        g.next_iid = 100;
        g.players[0].battle.push(inst(1, &["BT10-042"], true)); // suspended => a §11-2-7-1 target
        g.players[1].battle.push(inst(2, &["EX5-074"], false));
        g.players[1].hand = vec!["BT1-017".into()];

        // Before the grant the bar is not even armed: no ＜Sec A.＞, so the attack is legal for the
        // ordinary reason. Asserting it here keeps the test honest about WHICH gate opens below.
        assert!(
            !crate::state::has_security_attack(&g, &reg, 2),
            "Fanglongmon starts without ＜Security Attack＞"
        );

        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::PlayFromHand { player: 1, idx: 0 }),
            StepResult::AwaitDecision,
            "BT1-017's [On Play] pauses to pick which of your Digimon gains the keyword"
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![2])), StepResult::Idle);

        let c = e.committed();
        assert!(
            crate::state::has_security_attack(c, &reg, 2),
            "Fanglongmon now HAS ＜Security Attack＞, so Venusmon's flag is armed against it"
        );
        assert!(
            crate::legal_actions(c, &reg)
                .expect("board query settles")
                .contains(&Action::Attack {
                    attacker: 2,
                    target: crate::AttackTargetData::Digimon(1),
                }),
            "Fanglongmon isn't affected by the effects of your opponent's Digimon, so Venusmon's \
             'can't attack this Digimon' does not reach it"
        );
    }
}
