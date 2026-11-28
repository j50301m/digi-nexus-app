//! EX1-008 MetalGreymon（メタルグレイモン） — digimon / red / Lv.5 / DP 7000 / play 7 / Ultimate / Vaccine / [Cyborg].
//! Digivolve: colors red·black; cost 3; level 4.
//! Effect: 【アタック時】プレイヤーにアタックしたとき、DP4000以下の相手のデジモン1体を消滅させる。
//! Inherited: 【自分のターン】このデジモンが特徴に「マシーン型」か「竜人型」を持つ間、このデジモンは≪貫通≫（このデジモンがアタックしたバトルで相手のデジモンだけを消滅させたとき、このデジモンはセキュリティをチェックする）を得る。
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::ex1_008::DELETE_PROMPT;

fn when_attacking_player_delete(ctx: &Ctx) -> RunResult {
    let Event::Attacking {
        target: AttackTarget::Player,
        ..
    } = ctx.event.clone()
    else {
        return Ok(Outcome::Nothing); // only an attack DECLARED at a player
    };
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(4000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PROMPT,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

/// Inherited ＜Piercing＞ while the recipient Digimon's TOP card has [Machine] or [Dragonkin].
fn machine_or_dragonkin_piercing_condition(pctx: &PersistentCtx) -> bool {
    pctx.this_card().is_some_and(|d| {
        crate::card_query::catalog::ex1_008::TRAIT_EXACT_1.matches(&d)
            || crate::card_query::catalog::ex1_008::TRAIT_EXACT_2.matches(&d)
    })
}

pub static CARD: CardDef = CardDef {
    number: "EX1-008",
    name: "メタルグレイモン",
    card_type: CardType::Digimon,
    colors: &[Color::Red],
    attribute: Attribute::Vaccine,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Red],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            colors: &[Color::Black],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::CYBORG],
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
            "[When Attacking] When this Digimon attacks a player, delete 1 of your opponent's Digimon with 4000 DP or less.",
            "【アタック時】プレイヤーにアタックしたとき、DP4000以下の相手のデジモン1体を消滅させる。",
            "【攻擊時】攻擊玩家時，消滅對方1隻DP值4000以下的數碼寶貝。",
            "【攻击时】当攻击玩家时，消灭对方1只DP不高于4000的数码宝贝。",
        ),
    }],
    effects: &[Effect::new(
        When::WhenAttacking,
        EffectBox {
            turn: TurnScope::Unmarked,
            active_at: EffectLocation::Top,
            uses_per_turn: 0,
            condition: None,
            run: |ctx| when_attacking_player_delete(ctx),
        },
    )],
    persistent: &[Persistent {
        active_at: ActiveAt::Inherited,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::Conditional {
            condition: machine_or_dragonkin_piercing_condition,
            grants: &[Modifier::Keyword(Property::Piercing)],
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static ATK_BASE: CardDef = CardDef {
        number: "T-R4",
        name: "Red4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP4K: CardDef = CardDef {
        number: "T-O4",
        name: "Opp4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(4000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static OPP6K: CardDef = CardDef {
        number: "T-O6",
        name: "Opp6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    // A big suspended battle target that survives the §14 battle (so the attacker stays around).
    static OPP_BIG: CardDef = CardDef {
        number: "T-OBG",
        name: "OppBigmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(6),
        dp: CardNumber::new(12000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };
    // Non-Digimon security so the player attack itself doesn't win.
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };
    static DRAGON_TOP: CardDef = CardDef {
        number: "T-DRG",
        name: "Dragonmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        traits: &[crate::TypeTrait::DRAGONKIN],
        ..CardDef::EMPTY
    };
    static PLAIN_TOP: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(12),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str], susp: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(susp)
    }

    // Attack on a PLAYER → delete an opponent ≤4000; the 6000 survives.
    #[test]
    fn when_attacking_player_deletes_le_4000() {
        let reg = Registry::new(vec![&CARD, &ATK_BASE, &OPP4K, &OPP6K, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-R4", "EX1-008"], false)); // MetalGreymon top (attacker)
        g.players[1].security = vec!["T-OPT".into()];
        // suspended so neither can be declared a Blocker (keeps the effect-pick the only decision).
        g.players[1].battle.push(inst(10, &["T-O4"], true)); // 4000 → deletable
        g.players[1].battle.push(inst(11, &["T-O6"], true)); // 6000 → not a candidate
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { options, .. } => {
                    assert_eq!(options, vec![10], "only the ≤4000 opponent offered");
                    e.answer_choice(Answer::Iids(vec![10]))
                }
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        let c = e.committed();
        assert!(
            !c.players[1].battle.iter().any(|i| i.iid == 10),
            "≤4000 opponent deleted"
        );
        assert!(
            c.players[1].battle.iter().any(|i| i.iid == 11),
            "6000 opponent survives"
        );
    }

    // Attack on a DIGIMON (not a player) → the player-gated effect does NOT fire: a ≤4000 bystander
    // (untouched by the §14 battle, which is against the big suspended target) survives.
    #[test]
    fn when_attacking_digimon_no_delete() {
        let reg = Registry::new(vec![&CARD, &ATK_BASE, &OPP4K, &OPP_BIG]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 3;
        g.next_iid = 30;
        g.players[0]
            .battle
            .push(inst(1, &["T-R4", "EX1-008"], false)); // 7000 attacker
        g.players[1].battle.push(inst(10, &["T-OBG"], true)); // 12000 suspended battle target (survives)
        g.players[1].battle.push(inst(11, &["T-O4"], true)); // ≤4000 suspended bystander — must survive
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Digimon(10),
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 15 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(true));
        }
        assert!(
            e.committed().players[1].battle.iter().any(|i| i.iid == 11),
            "the ≤4000 bystander survives — the effect didn't fire on a Digimon attack"
        );
    }

    #[test]
    fn inherited_piercing_while_dragonkin_top_on_your_turn() {
        let reg = Registry::new(vec![&CARD, &DRAGON_TOP, &PLAIN_TOP]);
        let mut g = Game::new();
        g.turn = 0; // [Your Turn]
        g.players[0]
            .battle
            .push(inst(1, &["EX1-008", "T-DRG"], false)); // [Dragonkin] top → Piercing
        g.players[0]
            .battle
            .push(inst(2, &["EX1-008", "T-PLN"], false)); // no qualifying trait → none
        crate::persistent_test_support::assert_keyword_outcome(
            &g,
            &reg,
            1,
            Property::Piercing,
            true,
        );
        assert!(
            crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Dragonkin] ⇒ Piercing"
        );
        assert!(
            !crate::has_keyword(&g, &reg, 2, Property::Piercing),
            "no qualifying trait ⇒ none"
        );
        g.turn = 1;
        assert!(
            !crate::has_keyword(&g, &reg, 1, Property::Piercing),
            "[Your Turn] only"
        );
    }
}
