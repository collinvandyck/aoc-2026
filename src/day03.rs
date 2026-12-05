use itertools::Itertools;

pub fn run() -> anyhow::Result<()> {
    let program = parse(IN);
    println!("pt1: {}", distance(&program, false));
    println!("pt2: {}", distance(&program, true));
    Ok(())
}

fn distance(program: &str, pt2: bool) -> usize {
    let waypoints = "roygbv";
    let get_pos = |ch| waypoints.find(ch).unwrap();
    let mut pos = get_pos('r');
    let dist = |p1, p2| {
        if p1 < p2 {
            p2 - p1
        } else {
            p2 + waypoints.len() - p1
        }
    };
    if pt2 {
        let mut counts = program.chars().counts();
        let mut res = 0;
        'outer: loop {
            for i in 0..waypoints.len() {
                let next_pos = (pos + waypoints.len() - i) % waypoints.len();
                let waypoint = waypoints.chars().nth(next_pos).unwrap();
                if let Some(count) = counts.get_mut(&waypoint)
                    && *count > 0
                {
                    res += dist(pos, next_pos);
                    *count -= 1;
                    pos = next_pos;
                    continue 'outer;
                }
            }
            break;
        }
        return res;
    }
    program.chars().into_iter().fold(0, |acc, ch| {
        let chpos = get_pos(ch);
        let dlt = dist(pos, chpos);
        pos = chpos;
        acc + dlt
    })
}

fn parse(s: &str) -> String {
    s.trim().to_string()
}

#[cfg(test)]
mod test {
    use super::*;

    #[test]
    fn test_pt1() {
        assert_eq!(distance("roygbv", false), 11);
        assert_eq!(distance("vbgyor", false), 30);
        assert_eq!(distance("vvvvvv", false), 35);
        assert_eq!(distance(&parse(IN), false), 3660);
    }

    #[test]
    fn test_ex2() {
        assert_eq!(distance("vrvbvg", true), 33);
        assert_eq!(distance("groovyyoyo", true), 55);
        assert_eq!(distance("roygbvroygbvroygbv", true), 103);
        assert_eq!(distance(&parse(IN), true), 6067);
    }
}

static IN: &str = "
ovrvgogrovygooyoggoyyygvyvgogorygrggooyogyrrvggggroogggogrvvgggyvygvogrvvooovggryoooggorgogoygrrrrogvoooyovvvoorvyggyygrooogoooyygyygyvrrvyovgryvggvoryyogvvovyvgryorrrggovygvyvyorrogoroovvyoggyoyyoyovvgovoorgvrrrgooogvgvyrvvvoyyggyvgrvgvryyoyyryvggvrvoryogggogroogvygyorgyyyogrygogyyvoogrgvggoovvgoovygrggyoyrrvogooyrgygogygggogoyvyovoggryvogyovyorggggoggrygooyyooyyygryrvgogggovoororggyogorygggvyryrogoyovgyrvoygogoyvrvvyooyooogvoovvvyoogrroovorrgooggggggovrgoovooryvyyryrorvgvyrgrgrgooygygorogygggovyrvygogyygrrrgggygrooorgovygoryyoyoooyvgygvrvrvgoyoyogygrogyogrogoyvgoroggygvgvoroyvroyrgvoyorrorroygrgovgvooyrrvyrrvgvyovyyoryogrygrrgvygogvyrogvvogyovoygrgvoyggoogovyyygyvyroryrvvvyyyorvygooggrvggrryoyvrrrrgygyoroorgrygyrrgrvgovyoooygrroovyvogyvvvrgvryggyyggryoovyvygrryoroggvrygggoogogyvyrgoggrgoyorrggvgorgvorrorogrovvvoyyygogvggrovvyyvrooyygoygryrgrgrgyogvogoggyovovovrrygrvoogyvrgyvrryvyoyygvvyogyryroyrryvogvogvygyyrvgoovrgoogygyyvogoovorrgyyyyvgggvrovgooovvrororvvoyrvogvgovovryvgygoygogggggvgvygooyovyr
";
