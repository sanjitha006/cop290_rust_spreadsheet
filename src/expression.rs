fn find_r_c(i: usize, input: &str) -> Option<(i32, i32, usize)> {
    let mut r: i32 = 0;
    let mut c: i32 = 0;
    let chars: Vec<char> = input.chars().collect();
    let mut idx = i;
    // Parse the uppercase letter part for 'r'
    while idx < chars.len() && chars[idx].is_ascii_uppercase() {
        c = c * 26 + (chars[idx] as i32 - 'A' as i32 + 1);
        idx += 1;
    }
    if c == 0 {
        return None;
    }

    // Parse the digit part for 'c'
    while idx < chars.len() && chars[idx].is_ascii_digit() {
        r = r * 10 + (chars[idx] as i32 - '0' as i32);
        idx += 1;
    }

    if r == 0 {
        return None;
    }

    Some((r, c, idx))
}

fn find_val(i: usize, input: &str) -> Option<(i32, usize)> {
    let mut val: i32 = 0;
    let chars: Vec<char> = input.chars().collect();
    let mut idx = i;

    // Parse the digit part for 'val'
    while idx < chars.len() && chars[idx].is_ascii_digit() {
        val = val * 10 + (chars[idx] as i32 - '0' as i32);
        idx += 1;
    }

    Some((val, idx))
}

fn check(Spreadsheet: &Spreadsheet, i : i32, j : i32) -> bool {
    if i < 1 || i > Spreadsheet.rows || j < 1 || j > Spreadsheet.cols {
        return false;
    }
    true
}

fn find_row_and_column(Spreadsheet: &Spreadsheet, input: &str, v: &mut i32) {
    let l=input.len();
    let mut r : i32 = 0;
    let mut c : i32 = 0;
    
    r,c,i = match find_r_c(i as usize, input) {
        Some((r, c, i)) => (r, c, i),
        None => {*v = 0;return;},
    };
    if (input[i] != '='){*v=0;return;}
    i += 1;
    if check(Spreadsheet, r, c) == false {*v=0;return;}
    if(i==l){*v = 0;return;}
    Spreadsheet[r][c].formulae = input[i:l].to_string();
    if (Spreadsheet[r][c].formulae == "") {*v=0;return;}
    let mut recalc = 0;
    call_by_formulae(Spreadsheet, Spreadsheet[r][c].formulae, v, recalc, &mut r, &mut c);
}

fn call_by_formulae(Spreadsheet: &Spreadsheet, input: &str, v: &mut i3,recalc: &mut i32, r: &mut i32, c: &mut i32) {
    let mut i = 0;
    let mut val1 = 0;
    let mut val2 = 0;
    let mut k = 0;
    let l = input.len();
    let mut j = 0;
    let mut r1 = 0;
    let mut c1 = 0;
    let mut r2 = 0;
    let mut c2 = 0;
   
    int mut j = i;
    if(input[i].is_ascii_uppercase()){
        r1,c1,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(i==l){
            if check(Spreadsheet, r1, c1) == false {*v=0;return;}
            assigncell(Spreadsheet,r - 1,c - 1,r1-1,c1-1,v,recalc);
            if(*v == 0){return;}
            *v = 1;
            return;
        }
    }
    else{
        let mut neg = 1;
        if input[i] == '-' {
            neg = -1;
            i += 1;
        }
        if(i==l){*v = 0;return;}
        val,i = match find_val(i, input) {
            Some(val,i) => (val,i),
            None => {*v = 0;return;},
        };
        if(i==l){
            if check(Spreadsheet, r, c) == false {*v=0;return;}
            assignvalue(Spreadsheet, c - 1, r - 1, neg*val1,v ,recalc);
            if(*v == 0){return;}
            *v = 1;
            return;
        }
    }
    i = j;
    r1,c1,c2,r2 = 0,0,0,0;
    val2 = 0;
    val1 = 0;
    if(input[i:i+4]=="MIN("){
        i += 4;
        r1,c1,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ':'){*v = 0; return;}
        i += 1;
        r2,c2,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ')'){*v = 0;return;}
        i += 1;
        if(i!=l){*v = 0;return;}
        if check(Spreadsheet, r1, c1) == false {*v=0;return;}
        if check(Spreadsheet, r2, c2) == false {*v=0;return;}
        minimum(Spreadsheet,r-1,c-1,r1-1,c1-1,v,recalc);
        if(*v == 0){return;}
        *v = 1;
        return;

    }
    elif(input[i:i+4]=="MAX("){
        i += 4;
        r1,c1,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ':'){*v = 0; return;}
        i += 1;
        r2,c2,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ')'){*v = 0;return;}
        i += 1;
        if(i!=l){*v = 0;return;}
        if check(Spreadsheet, r1, c1) == false {*v=0;return;}
        if check(Spreadsheet, r2, c2) == false {*v=0;return;}
        maximum(Spreadsheet,r-1,c-1,r1-1,c1-1,v,recalc);
        if(*v == 0){return;}
        *v = 1;
        return;
    }
    elif(input[i:i+4]=="SUM("){
        i += 4;
        r1,c1,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ':'){*v = 0; return;}
        i += 1;
        r2,c2,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ')'){*v = 0;return;}
        i += 1;
        if(i!=l){*v = 0;return;}
        if check(Spreadsheet, r1, c1) == false {*v=0;return;}
        if check(Spreadsheet, r2, c2) == false {*v=0;return;}
        summation(Spreadsheet,r-1,c-1,r1-1,c1-1,v,recalc);
        if(*v == 0){return;}
        *v = 1;
        return;
    }
    elif(input[i:i+4]=="AVG("){
        i += 4;
        r1,c1,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ':'){*v = 0; return;}
        i += 1;
        r2,c2,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ')'){*v = 0;return;}
        i += 1;
        if(i!=l){*v = 0;return;}
        if check(Spreadsheet, r1, c1) == false {*v=0;return;}
        if check(Spreadsheet, r2, c2) == false {*v=0;return;}
        average(Spreadsheet,r-1,c-1,r1-1,c1-1,v,recalc);
        if(*v == 0){return;}
        *v = 1;
        return;
    }
    elif(input[i:i+4]=="STDEV("){
        i += 4;
        r1,c1,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ':'){*v = 0; return;}
        i += 1;
        r2,c2,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ')'){*v = 0;return;}
        i += 1;
        if(i!=l){*v = 0;return;}
        if check(Spreadsheet, r1, c1) == false {*v=0;return;}
        if check(Spreadsheet, r2, c2) == false {*v=0;return;}
        stdev(Spreadsheet,r-1,c-1,r1-1,c1-1,v,recalc);
        if(*v == 0){return;}
        *v = 1;
        return;
    }
    elif(input[i:i+4]=="SLEEP("){
        i += 4;
        r1,c1,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ':'){*v = 0; return;}
        i += 1;
        r2,c2,i = match find_r_c(i as usize, input) {
            Some((r, c, i)) => (r, c, i),
            None => {*v = 0;return;},
        };
        if(input[i] != ')'){*v = 0;return;}
        i += 1;
        if(i!=l){*v = 0;return;}
        if check(Spreadsheet, r1, c1) == false {*v=0;return;}
        if check(Spreadsheet, r2, c2) == false {*v=0;return;}
        count(Spreadsheet,r-1,c-1,r1-1,c1-1,v,recalc);
        if(*v == 0){return;}
        *v = 1;
        return;
    }
    else{
        while (input[i] && isupper(input[i])) {
            c1 = (c1) * 26 + (input[i] - 'A' + 1);
            i++;
        }
        let mut neg1 = 1;
        if input[i] == '-' {
            neg = -1;
            i += 1;
        }
        let mut c1check = i;
        while (input[i] && isdigit(input[i])) {
            r1 = (r1) * 10 + (input[i] - '0');
            i++;
        }
        if(i - c1check == 0){*v = 0;return;}
        if(c1 != 0){
            if check(Spreadsheet, r1, c1) == false {*v=0;return;}  
        }

        if(i==l){*v = 0;return;}
        if(input[i]!='*' && input[i]!='+' && input[i]!='-' && input[i]!='/') {*v=0;return;}
        char sign=input[i];
        i++;
        while (input[i] && isupper(input[i])) {
            c2 = c2 * 26 + (input[i] - 'A' + 1);
            i++;
        }
        let mut neg2 = 1;
        if input[i] == '-' {
            neg = -1;
            i += 1;
        } 
        let mut c2check = i;
        while (input[i] && isdigit(input[i])) {
            r2 = (r2) * 10 + (input[i] - '0');
            i++;
        }
        if(i - c1check == 0){*v = 0;return;}
        if(c2 != 0){
            if check(Spreadsheet, r2, c2) == false {*v=0;return;}  
        }
        if(i != l){*v=0;return;}
        if(sign=='+'){
            if(c1 == 0){
                if(c2==0){
                    additionwithvalues(Spreadsheet,r-1,c-1,neg1*r1,neg2*r2,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
                else{
                    additionofvalueandcell(Spreadsheet,r-1,c-1,neg1*c1,r2-1,c2-1,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
            }
            else{
                if(c2==0){
                    additionofcellandvalue(Spreadsheet,r-1,c-1,r1-1,c1-1,,neg2*r2,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
                else{
                    additionwithcells(Spreadsheet,r-1,c-1,r1-1,c1-1,r2-1,c2-1,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
            }
        }
        if(sign=='-'){
            if(c1 == 0){
                if(c2==0){
                    subtractionwithvalues(Spreadsheet,r-1,c-1,neg1*r1,neg2*r2,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
                else{
                    subtractionofvalueandcell(Spreadsheet,r-1,c-1,neg1*c1,r2-1,c2-1,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
            }
            else{
                if(c2==0){
                    subtractioncellandvalue(Spreadsheet,r-1,c-1,r1-1,c1-1,,neg2*r2,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
                else{
                    subtractionwithcells(Spreadsheet,r-1,c-1,r1-1,c1-1,r2-1,c2-1,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
            }
        }
        if(sign=='*'){
            if(c1 == 0){
                if(c2==0){
                    multiplicationwithvalues(Spreadsheet,r-1,c-1,neg1*r1,neg2*r2,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
                else{
                    multiplicationofvalueandcell(Spreadsheet,r-1,c-1,neg1*c1,r2-1,c2-1,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
            }
            else{
                if(c2==0){
                    multiplicationofcellandvalue(Spreadsheet,r-1,c-1,r1-1,c1-1,,neg2*r2,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
                else{
                    multiplicationwithcells(Spreadsheet,r-1,c-1,r1-1,c1-1,r2-1,c2-1,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
            }
        }
        if(sign=='/'){
            if(c1 == 0){
                if(c2==0){
                    divisionwithvalues(Spreadsheet,r-1,c-1,neg1*r1,neg2*r2,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
                else{
                    divisionofvalueandcell(Spreadsheet,r-1,c-1,neg1*c1,r2-1,c2-1,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
            }
            else{
                if(c2==0){
                    divisionofcellandvalue(Spreadsheet,r-1,c-1,r1-1,c1-1,,neg2*r2,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
                else{
                    divisionwithcells(Spreadsheet,r-1,c-1,r1-1,c1-1,r2-1,c2-1,v,recalc);
                    if(*v==0){return;}
                    *v = 1;
                    return;
                }
            }
        }

    }
    *v = 0;
    return;
}

fn calc(sheet: &Spreadsheet, r: i32, c: i32, v: &mut i32, recalc: &mut i32) {
    let cell = &sheet.cells[r][c];
    let formulae = &cell.formulae;

    call_by_formulae(sheet, formulae, v, recalc, r, c);

    *v = 1;
}
