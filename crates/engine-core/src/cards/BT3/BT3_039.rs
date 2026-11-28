//! BT3-039 Angewomon（エンジェウーモン） — Yellow Digimon, Lv.5, DP 6000, play cost 7, Ultimate, [Archangel], Vaccine.
//! Digivolve: Yellow Lv.4: Cost 3.
//! Effect: [When Digivolving] 1 of your opponent's Digimon gains ＜Security Attack -2＞ (This
//!         Digimon checks 2 fewer security cards) until the end of your opponent's next turn.
//! Inherited: [When Attacking] If you have 3 or fewer security cards, you may play 1 yellow level 3
//!            Digimon card from your hand without paying its memory cost.
//! Security: (none)
//!
//! - printed `[When Digivolving]` (`ActiveAt::Top`): a labeled mandatory pick of 1 OPPONENT Digimon
//!   → grant it ＜Security Attack -2＞ (`Op::GrantKeyword{ Kw::SecurityAttack(-2) }`) for the A3
//!   "until the end of your opponent's next turn" window. ＜Security Attack -N＞ stacks negatively
//!   in `security_check_count`. Skipped when the opponent has no Digimon.
//! - inherited `[When Attacking]` (`ActiveAt::Inherited`, fires for the attacking carrier): gated on
//!   the controller having ≤3 security cards; a "you may play 1 yellow level 3 Digimon from your
//!   hand for free" clause → `play_one_card_from_zones_gated` (labeled yes/no gate, then a mandatory
//!   labeled card pick; whole thing skipped if no candidate).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt3_039::PLAY_GATE;
use crate::decision::prompt::catalog::bt3_039::SEC_ATK_DOWN_PICK;

fn when_digivolving_grant_sec_atk(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_ATK_DOWN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-2),
        duration: Duration::UntilEndOfOpponentsNextTurn,
    }]))
}

/// A yellow level-3 Digimon card (the inherited play-from-hand filter).
fn yellow_lv3_digimon(d: LiveCard<'_>) -> bool {
    d.printed_card_type() == CardType::Digimon
        && d.printed_level().equal_to(3)
        && d.printed_colors().contains(&Color::Yellow)
}

fn inherited_attack_play_lv3(ctx: &ActivationCtx) -> RunResult {
    let p = ctx.controller;
    // "If you have 3 or fewer security cards" — gate.
    if ctx.game.security_len(p) > 3 {
        return Ok(Outcome::Nothing);
    }
    play_one_card_from_zones_gated(ctx, &[Zone::Hand], yellow_lv3_digimon, &PLAY_GATE)
}

pub static CARD: CardDef = CardDef {
    number: "BT3-039",
    name: "エンジェウーモン",
    card_type: CardType::Digimon,
    form: Form::Ultimate,
    colors: &[Color::Yellow],
    attribute: Attribute::Vaccine,
    level: CardNumber::new(5),
    dp: CardNumber::new(6000),
    play_cost: CardNumber::new(7),
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(4),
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
    traits: &[crate::TypeTrait::ARCHANGEL],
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
                "[When Digivolving] 1 of your opponent's Digimon gains ＜Security Attack -2＞ (This Digimon checks 2 fewer security cards) until the end of your opponent's next turn.",
                "【進化時】次の相手のターン終了時まで、相手のデジモン1体に≪セキュリティアタック-2≫（このデジモンがチェックするセキュリティの枚数-2）を与える。",
                "【進化時】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-2》（此數碼寶貝進行確認安全區的張數-2）。",
                "【进化时】直到下个对方的回合结束时为止，给与对方的1只数码宝贝《安防攻击-2》（此数码宝贝判定安防卡牌的张数-2）效果。",
            ),
        },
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
                "[When Attacking] If you have 3 or fewer security cards, you may play 1 yellow level 3 Digimon card from your hand without paying its memory cost.",
                "【アタック時】自分のセキュリティが3枚以下のとき、自分の手札から、黄のLv.3のデジモンカード1枚をコストを支払わずに登場できる。",
                "【攻擊時】我方安全區有3張卡片以下時，從我方手牌中，使1張黃色Lv.3的數碼寶貝卡不需耗費消耗值即可登場。",
                "【攻击时】当我方持有的安防卡牌不多于3张时，可以从我方的手牌中，不支付费用登场1张Lv.3的黄色数码宝贝卡牌。",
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
                run: |ctx| when_digivolving_grant_sec_atk(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| inherited_attack_play_lv3(ctx),
            },
        ),
    ],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static Y4: CardDef = CardDef {
        number: "T-Y4",
        name: "Yellow4mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    static FOE: CardDef = CardDef {
        number: "T-FOE",
        name: "Foemon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(5),
        ..CardDef::EMPTY
    };
    // The carrier over Angewomon (so the inherited [When Attacking] is live under it).
    static CARRIER: CardDef = CardDef {
        number: "T-CARR",
        name: "Carriermon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static Y3: CardDef = CardDef {
        number: "T-Y3",
        name: "Yellow3mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };
    static OPT: CardDef = CardDef {
        number: "T-OPT",
        name: "Optmon",
        card_type: CardType::Option,
        colors: &[Color::Red],
        play_cost: CardNumber::new(1),
        ..CardDef::EMPTY
    };

    fn stack_of(iid: crate::Iid, cards: &[&str], suspended: bool) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect()).with_suspended(suspended)
    }

    // [When Digivolving]: a chosen opponent Digimon gets ＜Security Attack -2＞ (its security check
    // count drops by 2).
    #[test]
    fn when_digivolving_grants_opponent_security_attack_minus_two() {
        let reg = Registry::new(vec![&CARD, &Y4, &FOE]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 10;
        g.players[0].battle.push(stack_of(1, &["T-Y4"], false)); // digivolve source
        g.players[1].battle.push(stack_of(10, &["T-FOE"], false)); // the grant target
        g.players[0].hand = vec!["BT3-039".into()];
        g.players[0].deck = vec!["T-Y4".into()]; // §8-1-3 bonus draw
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Digivolve {
                player: 0,
                hand_idx: 0,
                target: 1,
            }),
            StepResult::AwaitDecision
        );
        assert_eq!(e.answer_choice(Answer::Iids(vec![10])), StepResult::Idle);
        let c = e.committed();
        assert!(
            c.players[1].battle[0]
                .buffs()
                .iter()
                .any(|b| b.kind == BuffKind::Keyword(Kw::SecurityAttack(-2))),
            "opponent Digimon gained ＜Security Attack -2＞"
        );
    }

    // Inherited [When Attacking] with ≤3 security: a labeled yes/no gate, then play a yellow Lv.3
    // from hand for free.
    #[test]
    fn inherited_attacking_may_play_yellow_lv3_free() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &FOE, &Y3, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.memory = 0; // free play: cost not paid even at 0 memory
        g.next_iid = 50;
        // Angewomon (inherited) under a carrier — the inherited box is live.
        g.players[0]
            .battle
            .push(stack_of(1, &["BT3-039", "T-CARR"], false));
        g.players[0].hand = vec!["T-Y3".into()];
        g.players[0].security = vec!["T-OPT".into()]; // 1 ≤ 3
        g.players[1].security = vec!["T-OPT".into()];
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
                DecisionKind::YesNo | DecisionKind::Confirm => e.answer_choice(Answer::Bool(true)),
                DecisionKind::ChooseCards { .. } => e.answer_choice(Answer::Indices(vec![0])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Iids(vec![])),
            };
        }
        let c = e.committed();
        assert!(
            c.players[0]
                .battle
                .iter()
                .any(|i| i.stack_top().map(String::as_str) == Some("T-Y3")),
            "the yellow Lv.3 was played to the field"
        );
        assert!(
            !c.players[0].hand.iter().any(|x| x == "T-Y3"),
            "left the hand"
        );
    }

    // Inherited [When Attacking] with 4+ security: the gate fails, no play, no decision.
    #[test]
    fn inherited_no_play_with_four_or_more_security() {
        let reg = Registry::new(vec![&CARD, &CARRIER, &Y3, &OPT]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 1;
        g.players[0]
            .battle
            .push(stack_of(1, &["BT3-039", "T-CARR"], false));
        g.players[0].hand = vec!["T-Y3".into()];
        g.players[0].security = vec!["T-OPT".into(); 4]; // 4 > 3
        g.players[1].security = vec!["T-OPT".into()];
        let mut e = Engine::new(g, &reg);
        assert_eq!(
            e.act(Action::Attack {
                attacker: 1,
                target: crate::AttackTargetData::Player,
            }),
            StepResult::Idle
        );
        assert!(
            e.committed().players[0].hand.iter().any(|x| x == "T-Y3"),
            "stays in hand"
        );
    }
}
