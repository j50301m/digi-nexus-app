//! BT12-040 Sagomon（サゴモン） — Digimon / Yellow / Lv.5 / DP 7000 / play 7
//! digivolve: Yellow Lv.4: cost 3 · [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/＜Save＞ in text
//! Form: Ultimate · Attribute: Virus · Traits: [Wizard]
//! [Effect] [Special Digivolution Condition] [Digivolve] 3 from Lv.4 w/＜Save＞ in text
//!          When you would play this card from your hand, if your opponent has a Digimon with
//!          ＜Security Attack＞ in play, reduce the play cost by 3.
//! [Inherited] [When Attacking][Once Per Turn] Until the end of your opponent's turn, 1 of your
//!             opponent's Digimon gains ＜Security Attack -1＞.
//! [Security] (none)
//!
//! References: Q2172, §4-23-1, §4-23-3.

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_040::SECA_MINUS_PICK;

/// "your opponent has a Digimon with ＜Security Attack＞ in play" (Q2172, value-agnostic ±N).
fn opp_has_security_attacker(ctx: &Ctx) -> bool {
    ctx.all_digimons(Filter::opponent_digimon())
        .into_iter()
        .any(|iid| ctx.game.has_security_attack(ctx.registry, &iid))
}

fn would_be_played_reduce(ctx: &Ctx) -> RunResult {
    let Some((player, card)) = ctx.event.single_play() else {
        return Ok(Outcome::Nothing);
    };
    if *player != ctx.controller || card.as_str() != "BT12-040" {
        return Ok(Outcome::Nothing);
    }
    if !opp_has_security_attacker(ctx) {
        return Ok(Outcome::Nothing);
    }
    Ok(Outcome::replace(Replace::ReducePlayCost(3)))
}

fn inherited_when_attacking(ctx: &Ctx) -> RunResult {
    Ok(
        match ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SECA_MINUS_PICK)? {
            Some(iid) => Outcome::Sequence(vec![Op::GrantKeyword {
                targets: vec![iid],
                keyword: Kw::SecurityAttack(-1),
                duration: until_their_turn_end(ctx),
            }]),
            None => Outcome::Nothing,
        },
    )
}

pub static CARD: CardDef = CardDef {
    number: "BT12-040",
    name: "サゴモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Virus,
    form: Form::Ultimate,
    level: CardNumber::new(5),
    dp: CardNumber::new(7000),
    play_cost: CardNumber::new(7),
    digivolve: &[
        DigivolveReq {
            colors: &[Color::Yellow],
            level: Some(4),
            cost: 3,
            ..DigivolveReq::EMPTY
        },
        DigivolveReq {
            level: Some(4),
            cost: 3,
            prints_save: true,
            ..DigivolveReq::EMPTY
        },
    ],
    traits: &[crate::TypeTrait::WIZARD],
    effect_texts: &[
        EffectText {
            passive: &[],
            id: "inherited-1",
            registrations: &[1],
            section: EffectSection::Inherited,
            heading: Some(PromptText::new(
                "[When Attacking][Once Per Turn]",
                "【アタック時】[ターンに1回]",
                "【攻擊時】［每回合1次］",
                "【攻击时】[每回合1次]",
            )),
            text: PromptText::new(
                "[When Attacking][Once Per Turn] Until the end of your opponent's turn, 1 of your opponent's Digimon gains ＜Security Attack -1＞. (This Digimon checks 1 fewer security cards.)",
                "【アタック時】[ターンに1回]次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-1≫（このデジモンがチェックする枚数-1）を与える。",
                "【攻擊時】［每回合1次］在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-1》（此數碼寶貝進行確認的張數-1）。",
                "【攻击时】[每回合1次]直到下个对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-1》（此数码宝贝判定安防卡牌的张数-1）效果。",
            ),
        },
        EffectText {
            passive: &[],
            id: "main-r0",
            registrations: &[0],
            section: EffectSection::Main,
            heading: None,
            text: PromptText::new(
                "When you would play this card from your hand, if your opponent has a Digimon with ＜Security Attack＞ in play, reduce the play cost by 3.",
                "手札のこのカードを登場させるとき、≪セキュリティアタック≫を持つ相手のデジモンがいるなら、支払う登場コスト-3。",
                "使手牌中這張卡片登場時，若場上存在對方持有《安全區攻擊》的數碼寶貝，耗費登場消耗值-3。",
                "当将要从手牌中登场此卡牌时，若对方场上存在拥有《安防攻击》效果的数码宝贝，则需支付的登场费用-3。",
            ),
        },
    ],
    effects: &[
        Effect::hand(
            HandTiming::WouldBePlayed,
            EffectProgram {
                turn: TurnScope::Unmarked,
                uses_per_turn: 0,
                condition: None,
                run: |ctx| would_be_played_reduce(ctx),
            },
        ),
        Effect::new(
            When::WhenAttacking,
            EffectBox {
                turn: TurnScope::Unmarked,
                active_at: EffectLocation::Inherited,
                uses_per_turn: 1,
                condition: None,
                run: |ctx| inherited_when_attacking(ctx),
            },
        ),
    ],
    prints_save: true,
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    static SEC_ATTACKER: CardDef = CardDef {
        number: "T-SECA",
        name: "SecAmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::SecurityAttack(1)],
        ..CardDef::EMPTY
    };
    static PLAIN_OPP: CardDef = CardDef {
        number: "T-POPP",
        name: "Plainoppmon",
        card_type: CardType::Digimon,
        colors: &[Color::Blue],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        ..CardDef::EMPTY
    };
    static TOP6: CardDef = CardDef {
        number: "T-TOP6",
        name: "Top6mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(6),
        dp: CardNumber::new(11000),
        play_cost: CardNumber::new(11),
        ..CardDef::EMPTY
    };
    static OPP_D: CardDef = CardDef {
        number: "T-OPPD",
        name: "Oppdmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(5),
        dp: CardNumber::new(6000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    #[test]
    fn prints_save_true_from_its_own_requirement_line() {
        assert!(crate::TextRef::test_family(crate::TextFamily::Save).matches(&CARD));
        assert!(
            CARD.digivolve
                .iter()
                .any(|r| r.prints_save && r.level == Some(4) && r.cost == 3)
        );
    }

    #[test]
    fn would_be_played_reduces_by_3_with_opp_secatt() {
        let reg = Registry::new(vec![&CARD, &SEC_ATTACKER]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-040".into()];
        g.players[1].battle.push(inst(10, &["T-SECA"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(before - e.committed().memory, 4, "7 − 3 = 4 memory paid");
    }

    #[test]
    fn would_be_played_full_cost_without_opp_secatt() {
        let reg = Registry::new(vec![&CARD, &PLAIN_OPP]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10;
        g.next_iid = 50;
        g.players[0].hand = vec!["BT12-040".into()];
        g.players[1].battle.push(inst(10, &["T-POPP"]));
        let before = g.memory;
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::PlayFromHand { player: 0, idx: 0 });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            r = e.answer_choice(Answer::Bool(false));
        }
        assert_eq!(r, StepResult::Idle);
        assert_eq!(before - e.committed().memory, 7, "full cost 7");
    }

    #[test]
    fn inherited_grants_security_attack_minus_one() {
        let reg = Registry::new(vec![&CARD, &TOP6, &OPP_D]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 4;
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-040", "T-TOP6"])); // Sagomon buried
        g.players[1].battle.push(inst(10, &["T-OPPD"])); // grant target (survives — not the target)
        g.players[1].security = vec!["T-OPPD".into()]; // a security card so the player attack resolves
        let mut e = Engine::new(g, &reg);
        let mut r = e.act(Action::Attack {
            attacker: 1,
            target: crate::AttackTargetData::Player,
        });
        let mut guard = 0;
        while r == StepResult::AwaitDecision && guard < 20 {
            guard += 1;
            let kind = e.decision().expect("d").kind.selection_kind().clone();
            r = match kind {
                DecisionKind::ChooseDigimon { .. } => e.answer_choice(Answer::Iids(vec![10])),
                DecisionKind::ChoosePendingEffect { options } => {
                    e.answer_choice(Answer::Number(options.len() as i32))
                }
                _ => e.answer_choice(Answer::Bool(true)),
            };
        }
        assert!(
            crate::has_security_attack(e.committed(), &reg, 10),
            "opp Digimon gained ＜Security Attack -1＞"
        );
    }
}
