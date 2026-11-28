//! BT2-020 Gallantmon（デュークモン） — digimon / red / Lv.6 / DP 11000 / play 12 / Mega / Virus / [Holy Warrior]·[Royal Knight].
//! Digivolve: colors red; cost 4; level 5.
//! Effect: 【進化時】赤の自分のテイマーがいるとき、DP6000以下の相手のデジモン1体を消滅させる。【アタック時】相手のトラッシュ10枚ごとに、相手のセキュリティを1枚破棄する。
//! Inherited: (none)
//! Security: (none)

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt2_020::DELETE_PICK;

/// "you have a red Tamer in play" — any battle-area top card that is a Tamer with Red in its colors.
fn has_red_tamer(ctx: &Ctx) -> bool {
    ctx.game.battle(ctx.controller).any(|inst| {
        top_card_def(ctx.game, ctx.registry, inst.iid())
            .is_some_and(|d| d.is_tamer() && d.has_color(Color::Red))
    })
}

fn when_digivolving(ctx: &Ctx) -> RunResult {
    if !has_red_tamer(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(
        match ctx.pick_digimon_prompt(
            Filter::opponent_digimon()
                .max_dp(CardNumber::new(6000_i32).plus(ctx.dp_deletion_cap_bonus())),
            false,
            &DELETE_PICK,
        )? {
            Some(iid) => Outcome::Sequence(vec![Op::Delete { iid }]),
            None => Outcome::Nothing,
        },
    )
}

fn when_attacking_trash_security(ctx: &Ctx) -> RunResult {
    let opp = 1 - ctx.controller;
    let trash = ctx.game.trash_len(opp);
    // "1 security card for every 10 cards in their trash" = floor(trash / 10).
    let n = (trash / 10) as u8;
    if n == 0 {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::Sequence(vec![Op::TrashSecurityTop {
        player: opp,
        n,
    }]))
}

pub static CARD: CardDef = CardDef {
    number: "BT2-020",
    name: "デュークモン",
    card_type: CardType::Digimon,
    form: Form::Mega,
    colors: &[Color::Red],
    attribute: Attribute::Virus,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    digivolve: &[DigivolveReq {
        colors: &[Color::Red],
        level: Some(5),
        cost: 4,
        traits: &[],
        trait_fragments: &[],
        name: None,
        name_exact: None,
        under_name: None,
        prints_save: false,
        source_play_cost: None,
        in_text: None,
    }],
    traits: &[
        crate::TypeTrait::HOLY_WARRIOR,
        crate::TypeTrait::ROYAL_KNIGHT,
    ],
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
                "[When Digivolving] If you have a red Tamer in play, delete 1 of your opponent's Digimon with 6000 DP or less.",
                "【進化時】赤の自分のテイマーがいるとき、DP6000以下の相手のデジモン1体を消滅させる。",
                "【進化時】場上存在我方紅色馴獸師時，消滅對方1隻DP值6000以下的數碼寶貝。",
                "【进化时】当我方的场上存在红色驯兽师时，消灭对方1只DP不高于6000的数码宝贝。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-2",
            registrations: &[1],
            section: EffectSection::Main,
            heading: Some(PromptText::new(
                "[When Attacking]",
                "【アタック時】",
                "【攻擊時】",
                "【攻击时】",
            )),
            text: PromptText::new(
                "[When Attacking] Trash 1 of your opponent's security cards for every 10 cards in their trash.",
                "【アタック時】相手のトラッシュ10枚ごとに、相手のセキュリティを1枚破棄する。",
                "【攻擊時】對方的廢卡區每有10張卡片，即廢除對方1張安全區卡片。",
                "【攻击时】对方的废弃区中每有10张卡牌，丢弃对方的1张安防卡牌。",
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
                active_at: EffectLocation::Top,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| when_attacking_trash_security(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static BASE: CardDef = CardDef {
        number: "T-R5",
        name: "Red5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };
    static RED_TAMER: CardDef = CardDef {
        number: "T-RTM",
        name: "Red Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Red],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static MID: CardDef = CardDef {
        number: "T-MID",
        name: "Midmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(6),
        ..CardDef::EMPTY
    };
    static FILLER: CardDef = CardDef {
        number: "T-FILL",
        name: "Fillmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(2),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    fn registry() -> Registry {
        Registry::new(vec![&CARD, &BASE, &RED_TAMER, &MID, &FILLER])
    }

    // [When Digivolving] with a red Tamer deletes the ≤6000 opponent Digimon.
    #[test]
    fn when_digivolving_with_red_tamer_deletes() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["T-R5"]), inst(2, &["T-RTM"])];
        g.players[0].hand = vec!["BT2-020".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle = vec![inst(10, &["T-MID"])];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Digivolve {
            player: 0,
            hand_idx: 0,
            target: 1,
        });
        while r == StepResult::AwaitDecision {
            let kind = e
                .decision()
                .expect("decision")
                .kind
                .selection_kind()
                .clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(!e.committed().players[1].battle.iter().any(|i| i.iid == 10));
    }

    static BLUE_TAMER: CardDef = CardDef {
        number: "T-BTM",
        name: "Blue Tamer",
        card_type: CardType::Tamer,
        colors: &[Color::Blue],
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // Regression: "a red Tamer in play" is the Tamer's CURRENT colour. A printed-blue
    // Tamer an effect made red (§2-2 gained colour, Q1728) IS a red Tamer — the delete fires.
    #[test]
    fn when_digivolving_with_a_tamer_that_is_red_only_by_effect_deletes() {
        let reg = Registry::new(vec![&CARD, &BASE, &BLUE_TAMER, &MID, &FILLER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.memory = 6;
        g.next_iid = 30;
        let mut tamer = inst(2, &["T-BTM"]);
        tamer.buffs_mut().push(Buff::rule(
            BuffKind::AddColor(Color::Red),
            crate::DurationData::Permanent,
        ));
        g.players[0].battle = vec![inst(1, &["T-R5"]), tamer];
        g.players[0].hand = vec!["BT2-020".into()];
        g.players[0].deck = vec!["T-FILL".into()];
        g.players[1].battle = vec![inst(10, &["T-MID"])];
        let mut e = Engine::new(g, &reg);
        act_scripted(
            &mut e,
            Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            },
            &[Answer::Iids(vec![10])],
        );
        assert!(
            !e.committed().players[1].battle.iter().any(|i| i.iid == 10),
            "the Tamer is red NOW, so the ≤6000 delete fired"
        );
    }

    // [When Attacking]: with 25 cards in the opponent's trash, trash floor(25/10)=2 security cards.
    #[test]
    fn when_attacking_trashes_one_security_per_ten_trash() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["BT2-020"])];
        g.players[1].trash = vec!["T-FILL".into(); 25];
        g.players[1].security = vec!["T-FILL".into(); 5];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        let c = e.committed();
        // 5 security - 2 trashed = 3 (the attack's own security check may also reduce it, but
        // floor(25/10)=2 are trashed by THIS effect; assert at least 2 went to trash).
        assert!(
            c.players[1].security.len() <= 3,
            "2 security cards trashed for 25 trash (plus the attack's own check)"
        );
    }

    // [When Attacking]: fewer than 10 trash cards trashes nothing from security via this effect.
    #[test]
    fn when_attacking_below_ten_trash_trashes_nothing() {
        let reg = registry();
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 2;
        g.next_iid = 30;
        g.players[0].battle = vec![inst(1, &["BT2-020"])];
        g.players[1].trash = vec!["T-FILL".into(); 9];
        g.players[1].security = vec!["T-FILL".into(); 3];
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        while r == StepResult::AwaitDecision {
            r = e.answer_choice(Answer::Bool(true));
        }
        // Only the attack's own single security check removes a card (floor(9/10)=0 from the effect).
        assert_eq!(e.committed().players[1].security.len(), 2);
    }
}
