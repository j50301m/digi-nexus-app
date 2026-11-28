//! BT12-044 Lampmon（ランプモン） — Digimon / Yellow / Lv.6 / DP 11000 / play 12
//! digivolve: Yellow Lv.5: cost 3
//! Form: Mega · Attribute: Data · Traits: [Wizard]
//! [Effect]
//!   [When Digivolving] Until the end of your opponent's turn, 1 of your opponent's Digimon gains
//!     ＜Security Attack -2＞.
//!   [Your Turn] This Digimon gains ＜Security Attack +1＞ for each of your opponent's Digimon with
//!     ＜Security Attack＞.
//! [Inherited] (none)
//! [Security] (none)
//! Q&A: Q2177/Q2171 — "Digimon with ＜Security Attack＞" = an opponent Digimon affected by ＜Sec A. +N＞
//!   or ＜Sec A. -N＞ (value-agnostic PRESENCE, not just positive).

use crate::cards::prelude::*;

use crate::decision::prompt::catalog::bt12_044::SEC_DOWN_PICK;

fn when_digivolving(ctx: &Ctx) -> RunResult {
    let Some(target) =
        ctx.pick_digimon_prompt(Filter::opponent_digimon(), false, &SEC_DOWN_PICK)?
    else {
        return Ok(Outcome::Nothing);
    };
    Ok(Outcome::Sequence(vec![Op::GrantKeyword {
        targets: vec![target],
        keyword: Kw::SecurityAttack(-2),
        duration: until_their_turn_end(ctx),
    }]))
}
pub static CARD: CardDef = CardDef {
    number: "BT12-044",
    name: "ランプモン",
    card_type: CardType::Digimon,
    colors: &[Color::Yellow],
    attribute: Attribute::Data,
    form: Form::Mega,
    level: CardNumber::new(6),
    dp: CardNumber::new(11000),
    play_cost: CardNumber::new(12),
    traits: &[crate::TypeTrait::WIZARD],
    digivolve: &[DigivolveReq {
        colors: &[Color::Yellow],
        level: Some(5),
        cost: 3,
        ..DigivolveReq::EMPTY
    }],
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
            "[When Digivolving] Until the end of your opponent's turn, 1 of your opponent's Digimon gains ＜Security Attack -2＞. (This Digimon checks 2 fewer security cards.)",
            "【進化時】次の相手のターン終了まで、相手のデジモン1体に≪セキュリティアタック-2≫（このデジモンのチェックする枚数-2）を与える。",
            "【進化時】在下一個對方回合結束前，造成對方1隻數碼寶貝《安全區攻擊-2》（此數碼寶貝進行確認的張數-2）。",
            "【进化时】直到下个对方的回合结束为止，给与对方的1只数码宝贝《安防攻击-2》（此数码宝贝判定安防卡牌的张数-2）效果。",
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
        active_at: ActiveAt::Top,
        scope: Scope::This,
        turn: TurnScope::YourTurn,
        apply: PersistentApply::RecipientCountedSecurityAttack {
            count: |pctx| {
                let (owner, _) = crate::find_instance(pctx.game, pctx.self_iid.as_ref()?)?;
                let recipient = pctx.for_controller(owner);
                recipient
                    .count_battle(Side::Opponent, |i| {
                        top_card_def(pctx.game, pctx.registry, i.iid())
                            .is_some_and(|d| d.is_digimon())
                            && pctx.has_security_attack(&i.iid())
                    })
                    .nonzero()
            },
            amount: 1,
        },
    }],
    ..CardDef::EMPTY
};

#[cfg(test)]
mod tests {
    use super::*;

    fn inst(iid: crate::Iid, cards: &[&str]) -> Instance {
        Instance::new(iid, cards.iter().map(|c| c.to_string()).collect())
    }

    // An opponent Digimon that PRINTS ＜Security Attack +1＞ (so it "has ＜Security Attack＞").
    static SEC_DGM: CardDef = CardDef {
        number: "T-SEC",
        name: "Secmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(4),
        dp: CardNumber::new(5000),
        play_cost: CardNumber::new(4),
        properties: &[Property::SecurityAttack(1)],
        ..CardDef::EMPTY
    };
    static PLAIN: CardDef = CardDef {
        number: "T-PLN",
        name: "Plainmon",
        card_type: CardType::Digimon,
        colors: &[Color::Red],
        level: CardNumber::new(3),
        dp: CardNumber::new(3000),
        play_cost: CardNumber::new(3),
        ..CardDef::EMPTY
    };

    // The Yellow Lv.5 Lampmon digivolves off (printed line: Yellow Lv.5, cost 3).
    static Y5: CardDef = CardDef {
        number: "T-Y5",
        name: "Yellow5mon",
        card_type: CardType::Digimon,
        colors: &[Color::Yellow],
        level: CardNumber::new(5),
        dp: CardNumber::new(7000),
        play_cost: CardNumber::new(7),
        ..CardDef::EMPTY
    };

    // [When Digivolving]: the chosen opponent Digimon gains ＜Security Attack -2＞.
    #[test]
    fn when_digivolving_grants_security_attack_minus_two() {
        let reg = Registry::new(vec![&CARD, &SEC_DGM, &PLAIN, &Y5]);
        let mut g = Game::new();
        g.turn = 0;
        g.phase = Phase::Main;
        g.turn_count = 5;
        g.memory = 10; // above the digivolve cost of 3
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["T-Y5"]));
        g.players[1].battle.push(inst(10, &["T-PLN"]));
        g.players[0].hand = vec!["BT12-044".into()];
        g.players[0].deck = vec!["T-PLN".into()]; // §8-1-3 bonus draw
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
        let c = e.committed();
        assert_eq!(
            c.players[0]
                .battle
                .iter()
                .find(|i| i.iid == 1)
                .and_then(|i| i.stack_top())
                .map(String::as_str),
            Some("BT12-044")
        );
        assert!(
            crate::collect_modifiers(c, &reg, 10)
                .contains(&Modifier::Keyword(Property::SecurityAttack(-2))),
            "the opponent Digimon carries ＜Security Attack -2＞"
        );
        assert_eq!(c.memory, 7, "the printed Lv.5 line cost 3");
    }

    // [Your Turn]: Lampmon gains ＜Sec A. +1＞ for each opponent Digimon with ＜Security Attack＞.
    #[test]
    fn your_turn_scales_with_opponent_security_attack_digimon() {
        let reg = Registry::new(vec![&CARD, &SEC_DGM, &PLAIN]);
        let mut g = Game::new();
        g.turn = 0; // p0's turn → [Your Turn] live
        g.next_iid = 50;
        g.players[0].battle.push(inst(1, &["BT12-044"]));
        // Two opponent Digimon WITH ＜Sec A.＞ + one plain (no ＜Sec A.＞).
        g.players[1].battle.push(inst(10, &["T-SEC"]));
        g.players[1].battle.push(inst(11, &["T-SEC"]));
        g.players[1].battle.push(inst(12, &["T-PLN"]));
        // Lampmon (iid 1) gains ＜Sec A. +2＞ (2 opp Digimon with ＜Sec A.＞).
        let mods = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            mods.contains(&Modifier::Keyword(Property::SecurityAttack(2))),
            "gains ＜Sec A. +2＞ for the 2 opp ＜Sec A.＞ Digimon: {mods:?}"
        );
        // On the opponent's turn the [Your Turn] grant is OFF (no ＜Sec A.＞ grant).
        g.turn = 1;
        let mods_off = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            !mods_off
                .iter()
                .any(|m| matches!(m, Modifier::Keyword(Property::SecurityAttack(_)))),
            "[Your Turn] grant is off on the opponent's turn"
        );
    }

    // Recursion safety: two Lampmon (one on each side), both with ＜Sec A.＞ printed-ish via the grant,
    // must TERMINATE (the KeywordCounter reads the BASE keyword pass, never its own granting pass).
    #[test]
    fn two_lampmon_both_sides_terminate() {
        let reg = Registry::new(vec![&CARD, &SEC_DGM]);
        let mut g = Game::new();
        g.turn = 0;
        g.next_iid = 50;
        // p0 Lampmon + an opp ＜Sec A.＞ Digimon; p1 Lampmon + an opp (p0-side) ＜Sec A.＞ Digimon.
        g.players[0].battle.push(inst(1, &["BT12-044"]));
        g.players[0].battle.push(inst(2, &["T-SEC"]));
        g.players[1].battle.push(inst(10, &["BT12-044"]));
        g.players[1].battle.push(inst(11, &["T-SEC"]));
        // p0 Lampmon (turn 0 = its [Your Turn]): counts p1's ＜Sec A.＞ Digimon (iid 11 → +1).
        // iid 10 is a Lampmon with no printed ＜Sec A.＞ whose [Your Turn] grant is OFF. The reads
        // simply TERMINATE (no stack overflow) — the KeywordCounter is excluded from the keyword pass.
        let m1 = crate::collect_modifiers(&g, &reg, 1);
        assert!(
            m1.contains(&Modifier::Keyword(Property::SecurityAttack(1))),
            "p0 Lampmon gains +1 (one opp ＜Sec A.＞ Digimon): {m1:?}"
        );
        // p1 Lampmon on p0's turn: its [Your Turn] is OFF (no grant), and the read terminates.
        let m10 = crate::collect_modifiers(&g, &reg, 10);
        assert!(
            !m10.iter()
                .any(|m| matches!(m, Modifier::Keyword(Property::SecurityAttack(_)))),
            "off-turn Lampmon grants nothing, terminates: {m10:?}"
        );
    }
}
