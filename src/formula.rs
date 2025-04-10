fn additionofcellandvalue(sheet: &mut Spreadsheet,r : i32,c: i32,r1: i32,c1: i32,val: i32,v: &mut i32,recalc: &mut i32,) {
    if *recalc == 1 {
        if sheet.cells[r1][c1].is_error {
            sheet.cells[r][c].is_error = true;
        } else {
            sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
            sheet.cells[r][c].is_error = false;
        }
        *v = 1;
        return;
    } else {
        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root = None;
        root = insert(root, r1, c1);
    
        sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
        sheet.cells[r][c].adj = root.clone();
    
        if check_cycle(sheet, r, c) {
            if !sheet.cells[r1][c1].is_error {
                sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
                sheet.cells[r][c].is_error = false;
            } else {
                sheet.cells[r][c].is_error = true;
            }
            recalculate(sheet, r, c);
        } else {
            // Restore previous state if cycle check fails
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r1][c1].radj, r, c);
            *v = 0;
            return;
        }
    
        *v = 1;
    }
}

fn additionofvalueandcell(sheet: &mut Spreadsheet, r : i32, c : i32,val : i32 , r : i322, c2 : i32,v: &mut i32,recalc: &mut i32){
    if(*recalc==1){
        if(sheet.cells[r2][c2].is_error) sheet.cells[r][c].is_error=true;
        else {sheet.cells[r][c].value = val + sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
        *v=1;
        return;
    }
    
    else {
        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root = None;
        root = insert(root, r1, c1);
    
        sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
        sheet.cells[r][c].adj = root.clone();
    
        if check_cycle(sheet, r, c) {
            if !sheet.cells[r2][c2].is_error {
                sheet.cells[r][c].value = val + sheet.cells[r2][c2].value;
                sheet.cells[r][c].is_error = false;
            } else {
                sheet.cells[r][c].is_error = true;
            }
            recalculate(sheet, r, c);
        } else {
            // Restore previous state if cycle check fails
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r1][c1].radj, r, c);
            *v = 0;
            return;
        }
    
        *v = 1;
    }
}


fn additionwithcells(Spreadsheet *sheet, r : i32, c : i32,r : i321, c1 : i32, r : i322, c2 : i32,v: &mut i32,recalc: &mut i32){
    if(*recalc==1){
     
        if(sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error) sheet.cells[r][c].is_error=true;
        else {sheet.cells[r][c].value = sheet.cells[r1][c1].value + sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
        *v=1;
}
   
else {
    let old_adj = sheet.cells[r][c].adj.clone();
    let old_radj = sheet.cells[r][c].radj.clone();
    let root_depends_on = sheet.cells[r][c].adj.clone();
    dfs_remove_depend(sheet, &root_depends_on, r, c);

    let mut root = None;
    root = insert(root, r1, c1);
    root = insert(root, r2, c2);
    sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj.clone(), r, c);
    sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
    sheet.cells[r][c].adj = root.clone();

    if(check_cycle(sheet,r,c)){
        if(sheet->cells[r1][c1].is_error || sheet->cells[r2][c2].is_error) sheet->cells[r][c].is_error=true;
        else {sheet->cells[r][c].value = sheet->cells[r1][c1].value + sheet->cells[r2][c2].value;sheet->cells[r][c].is_error=false;}
        recalculate(sheet,r,c);
    } else {
        // Restore previous state if cycle check fails
        sheet.cells[r][c].adj = old_adj;
        sheet.cells[r][c].radj = old_radj;
        dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
        delete_node(&mut sheet.cells[r1][c1].radj, r, c);
        delete_node(&mut sheet.cells[r2][c2].radj, r, c);
        *v = 0;
        return;
    }

    *v = 1;
}
return;
}

fn additionwithvalues(Spreadsheet *sheet, r : i32, c : i32,v1 : i32,v2 : i32,v: &mut i32,recalc: &mut i32){
    // int prev_val=sheet.cells[r][c].value;
    sheet.cells[r][c].value = v1+v2;sheet.cells[r][c].is_error=false;
    *v=1;
    //update_cell(sheet," 0");
    if(*recalc==0){
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet,&root_depends_on,r,c);
        sheet.cells[r][c].adj=NULL;
        recalculate(sheet,r,c);
        *v=1;
}
    return;

}
fn multiplicationofcellandvalue(Spreadsheet *sheet, r : i32, c : i32, r : i321, c1 : i32,val : i32,v: &mut i32,recalc: &mut i32){
    if(*recalc==1){
        if(sheet.cells[r1][c1].is_error) sheet.cells[r][c].is_error=true;
        else {sheet.cells[r][c].value = val * sheet.cells[r1][c1].value;sheet.cells[r][c].is_error=false;}
        
        *v=1;
    }
    
    // return;
    
        // sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
        // *v=1;
        // return;
    else{
        
        // sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;

        let old_adj=sheet.cells[r][c].adj.clone();
        let old_radj=sheet.cells[r][c].radj.clone();
        let root_depends_on=sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet,&root_depends_on,r,c);
        let mut root = None;
        root=insert(root,r1,c1);
        sheet.cells[r1][c1].radj=insert(sheet.cells[r1][c1].radj.clone(),r,c);
        sheet.cells[r][c].adj=root.clone();

        if(check_cycle(sheet,r,c)){
            if(sheet.cells[r1][c1].is_error) sheet.cells[r][c].is_error=true;
            else {sheet.cells[r][c].value = val * sheet.cells[r1][c1].value;sheet.cells[r][c].is_error=false;}
            recalculate(sheet,r,c);
        }else{
            sheet.cells[r][c].adj=old_adj;
            sheet.cells[r][c].radj=old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r1][c1].radj, r, c);
           
            *v=0;
            return;
        }
        *v=1;
    }
    return;
    //update_cell(sheet," 0");

}
fn multiplicationwithcells(Spreadsheet *sheet, r : i32, c : i32,r : i321, c1 : i32, r2 : i32, c2 : i32,v: &mut i32,recalc: &mut i32){
    if(*recalc==1){
        if(sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error ) sheet.cells[r][c].is_error=true;
        else {sheet.cells[r][c].value = (sheet.cells[r1][c1].value) * sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
        *v=1;
    }
    else{
        // sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root = None;
        root = insert(root, r1, c1);
        root = insert(root, r2, c2);
        sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj.clone(), r, c);
        sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
        sheet.cells[r][c].adj = root.clone();

        if(check_cycle(sheet,r,c)){
            if(sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error ) sheet.cells[r][c].is_error=true;
            else {sheet.cells[r][c].value = (sheet.cells[r1][c1].value) * sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
            recalculate(sheet,r,c);
        }else{
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r1][c1].radj, r, c);
            delete_node(&mut sheet.cells[r2][c2].radj, r, c);
            *v=0;
            return;
        }
        *v=1;
}
    return;
    //update_cell(sheet," 0");
    
}
fn multiplicationofvalueandcell(Spreadsheet *sheet, r : i32, c : i32,val : i32 , r2 : i32, c2 : i32,v: &mut i32,recalc: &mut i32){
    if(*recalc==1){
        
        if(sheet.cells[r2][c2].is_error) sheet.cells[r][c].is_error=true;
        else {sheet.cells[r][c].value = val * sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
        *v=1;
    }
    
    
    //update_cell(sheet," 0");
    if(*recalc==0){

        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root = None;
        root = insert(root, r2, c2);
        sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj.clone(), r, c);
        sheet.cells[r][c].adj = root.clone();

        if(check_cycle(sheet,r,c)){
            if(sheet.cells[r2][c2].is_error) sheet.cells[r][c].is_error=true;
            else {sheet.cells[r][c].value = val * sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
            recalculate(sheet,r,c);
        }else{
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r2][c2].radj, r, c);
            *v=0;
            return;
        }
        *v=1;
    }
    return;
    //update_cell(sheet," 0");

}
fn multiplicationwithvalues(Spreadsheet *sheet, r : i32, c : i32,v1 : i32,v2 : i32,v: &mut i32,recalc: &mut i32){
    sheet.cells[r][c].value = v1*v2;sheet.cells[r][c].is_error=false;
    *v=1;
    //update_cell(sheet," 0");
    if(*recalc==0){
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet,&root_depends_on,r,c);
        sheet.cells[r][c].adj=NULL;
        recalculate(sheet,r,c);
        *v=1;
    }
    return;

    
}

fn subtractionwithcells(Spreadsheet *sheet, r : i32, c : i32,r1 : i32, c1 : i32, r2 : i32, c2 : i32,v: &mut i32,int*recalc){
    if(*recalc==1){
        if(sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error) sheet.cells[r][c].is_error=true;
        else {sheet.cells[r][c].value = sheet.cells[r1][c1].value - sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
        *v=1;
    }
    else{
        // sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root = None;
        root = insert(root, r1, c1);
        root = insert(root, r2, c2);
        sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj.clone(), r, c);
        sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
        sheet.cells[r][c].adj = root.clone();

        if(check_cycle(sheet,r,c)){
            
            if(sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error) sheet.cells[r][c].is_error=true;
            else {sheet.cells[r][c].value = sheet.cells[r1][c1].value - sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
            recalculate(sheet,r,c);
        }else{
            printf("yescycle\n");
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r1][c1].radj, r, c);
            delete_node(&mut sheet.cells[r2][c2].radj, r, c);
            
            *v=0;
            return;
        }
        *v=1;
}
    return;
    //update_cell(sheet," 0");
    
}
fn subtractionwithvalues(Spreadsheet *sheet, r : i32, c : i32,v1 : i32,v2 : i32,v: &mut i32,recalc: &mut i32){
    sheet.cells[r][c].value = v1- v2;sheet.cells[r][c].is_error=false;
    *v=1;
    //update_cell(sheet," 0");
    if(*recalc==0){
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet,&root_depends_on,r,c);
        sheet.cells[r][c].adj=NULL;
        recalculate(sheet,r,c);
        *v=1;
}
    return;
    
}
fn subtractionofcellandvalue(Spreadsheet *sheet, r : i32, c : i32, r1 : i32, c1 : i32,val : i32,v: &mut i32,recalc: &mut i32){
    
    if(*recalc==1){
        if(sheet.cells[r1][c1].is_error) sheet.cells[r][c].is_error=true;
        else {sheet.cells[r][c].value = sheet.cells[r1][c1].value - val;sheet.cells[r][c].is_error=false;}
        *v=1;
        return;
    }else{
        
        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root = None;
        root = insert(root, r1, c1);
        sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
        sheet.cells[r][c].adj = root.clone();

        if(check_cycle(sheet,r,c)){
            if(sheet.cells[r1][c1].is_error) sheet.cells[r][c].is_error=true;
            else {sheet.cells[r][c].value = sheet.cells[r1][c1].value - val;sheet.cells[r][c].is_error=false;}
            recalculate(sheet,r,c);
        }else{
            
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r1][c1].radj, r, c);
            *v=0;
            return;
        }
        *v=1;
}
    return;
    //update_cell(sheet," 0");
}
fn subtractionofvalueandcell(Spreadsheet *sheet, r : i32, c : i32,val : i32 , r2 : i32, c2 : i32,v: &mut i32,recalc: &mut i32){
    if(*recalc==1){
        if(sheet.cells[r2][c2].is_error) sheet.cells[r][c].is_error=true;
        else {sheet.cells[r][c].value = val - sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
        *v=1;
    }
    else{
        // sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
    
        let mut root = None;
        root = insert(root, r2, c2);
        sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj.clone(), r, c);
        sheet.cells[r][c].adj = root.clone();
    

        if(check_cycle(sheet,r,c)){
            if(sheet.cells[r2][c2].is_error) sheet.cells[r][c].is_error=true;
            else {sheet.cells[r][c].value = val - sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
            recalculate(sheet,r,c);
        }else{
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r2][c2].radj, r, c);
        
            *v=0;
            return;
        }
        *v=1;
}
    return;
    //update_cell(sheet," 0");
}

// update division with checks whether value is not zero or not
fn divisionwithcells(Spreadsheet *sheet, r : i32, c : i32,r1 : i32, c1 : i32, r2 : i32, c2 : i32,v: &mut i32,recalc: &mut i32){
    
    if(*recalc==1){
        if(sheet.cells[r2][c2].value==0 || sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error) sheet.cells[r][c].is_error=true;
        else {sheet.cells[r][c].value = (int)(sheet.cells[r1][c1].value) / sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
        *v=1;
    }
   
    
    //update_cell(sheet," 0");
    else{
        // sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root = None;
        root = insert(root, r1, c1);
        root = insert(root, r2, c2);
        sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj.clone(), r, c);
        sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
        sheet.cells[r][c].adj = root.clone();
        if(check_cycle(sheet,r,c)){
            
            if(sheet.cells[r2][c2].value==0 || sheet.cells[r1][c1].is_error || sheet.cells[r2][c2].is_error) sheet.cells[r][c].is_error=true;
            else {sheet.cells[r][c].value = (int)(sheet.cells[r1][c1].value) / sheet.cells[r2][c2].value;sheet.cells[r][c].is_error=false;}
            recalculate(sheet,r,c);
            
        }else{
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r1][c1].radj, r, c);
            delete_node(&mut sheet.cells[r2][c2].radj, r, c);
            *v=0;
            return;
        }
        *v=1;
}
    return;
    //update_cell(sheet," 0");
    
}
fn divisionofcellandvalue(Spreadsheet *sheet, r : i32, c : i32, r1 : i32, c1 : i32,val : i32,v: &mut i32,recalc: &mut i32){
    if(*recalc==1){
        *v=1;
        if(val==0 || sheet.cells[r1][c1].is_error) sheet.cells[r][c].is_error=true; 
            else {sheet.cells[r][c].value = (int)(sheet.cells[r1][c1].value/val);sheet.cells[r][c].is_error=false;  }

    }
    else{

        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root = None;
        root = insert(root, r1, c1);
        sheet.cells[r1][c1].radj = insert(sheet.cells[r1][c1].radj.clone(), r, c);
        sheet.cells[r][c].adj = root.clone();

        if(check_cycle(sheet,r,c)){
            if(val==0 || sheet.cells[r1][c1].is_error) sheet.cells[r][c].is_error=true; 
            else {sheet.cells[r][c].value = (int)(sheet.cells[r1][c1].value/val);sheet.cells[r][c].is_error=false;  }
            recalculate(sheet,r,c);
        }else{
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r1][c1].radj, r, c);
            *v=0;
            return;
        }
        *v=1;
    }
    return;
    //update_cell(sheet," 0");
}
fn divisionofvalueandcell(Spreadsheet *sheet, r : i32, c : i32,val : i32 , r2 : i32, c2 : i32,v: &mut i32,recalc: &mut i32){
    
    //update_cell(sheet," 0");
    printf("value of cell %d\n",sheet.cells[r2][c2].value);
    if(*recalc==1){
        if(sheet.cells[r2][c2].value==0 || sheet.cells[r2][c2].is_error) {sheet.cells[r][c].is_error=true;}  
        else {sheet.cells[r][c].value = (int)(val/sheet.cells[r2][c2].value);sheet.cells[r][c].is_error=false;}
        *v=1;
    }

    else{
    
        let old_adj = sheet.cells[r][c].adj.clone();
        let old_radj = sheet.cells[r][c].radj.clone();
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root = None;
        root = insert(root, r2, c2);
        sheet.cells[r2][c2].radj = insert(sheet.cells[r2][c2].radj.clone(), r, c);
        sheet.cells[r][c].adj = root.clone();

        if(check_cycle(sheet,r,c)){
            if(sheet.cells[r2][c2].value==0 || sheet.cells[r2][c2].is_error) {sheet.cells[r][c].is_error=true;}  
            else {sheet.cells[r][c].value = (int)(val/sheet.cells[r2][c2].value);sheet.cells[r][c].is_error=false;}
            recalculate(sheet,r,c);
        }else{
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r][c].adj, r, c);
            delete_node(&mut sheet.cells[r2][c2].radj, r, c);
            *v=0;
            return;
        }
        *v=1;
    }
    return;
    //update_cell(sheet," 0");
}
fn divisionofvalues(Spreadsheet *sheet, r : i32,c : i32, v1 : i32,v2 : i32,v: &mut i32,recalc: &mut i32){
    if(v2==0) sheet.cells[r][c].is_error=true;
    else {sheet.cells[r][c].value = (int)(v1/v2); sheet.cells[r][c].is_error=false;}
    *v=1;
    
    if(*recalc==0){
        let root_depends_on = sheet.cells[r][c].adj.clone();
        dfs_remove_depend(sheet,&root_depends_on,r,c);
        sheet.cells[r][c].adj=NULL;
        recalculate(sheet,r,c);
        *v=1;
    }
    return;
}

fn assignvalue(Spreadsheet *sheet, r : i32, c : i32, val : i32,v: &mut i32,recalc: &mut i32) {    
    sheet.cells[r][c].value = val;
    sheet.cells[r][c].is_error=false;
    // printf("value assigned\n");
   
    //update_cell(sheet," 0");
    if(*recalc==0){
        Node*root_depends_on=sheet.cells[r][c].adj;
        dfs_remove_depend(sheet,root_depends_on,r,c);
        sheet.cells[r][c].adj=NULL;
        recalculate(sheet,r,c);
        
    }
    *v=1;
    return;
}

fn assigncell(Spreadsheet *sheet, r : i32, c : i32, r1 : i32, c1 : i32,v: &mut i32,recalc: &mut i32) {
    if(*recalc==1){
        if(sheet.cells[r1][c1].is_error)  sheet.cells[r][c].is_error=true;
        else {sheet.cells[r][c].value = sheet.cells[r1][c1].value;sheet.cells[r][c].is_error=false;}
        *v=1;
    }
   
    
    // return;
    
        // sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;
        // *v=1;
        // return;
    else{
        
        // sheet.cells[r][c].value = val + sheet.cells[r1][c1].value;

        Node*old_adj=sheet.cells[r][c].adj;
        Node*old_radj=sheet.cells[r][c].radj;
        Node*root_depends_on=sheet.cells[r][c].adj;
        dfs_remove_depend(sheet,root_depends_on,r,c);
        Node*root=NULL;
        root=insert(root,r1,c1);
        sheet.cells[r1][c1].radj=insert(sheet.cells[r1][c1].radj,r,c);
        sheet.cells[r][c].adj=root;

        if(check_cycle(sheet,r,c)){
            if(sheet.cells[r1][c1].is_error)  sheet.cells[r][c].is_error=true;
            else {sheet.cells[r][c].value = sheet.cells[r1][c1].value;sheet.cells[r][c].is_error=false;}
            recalculate(sheet,r,c);
        }else{
            sheet.cells[r][c].adj=old_adj;
            sheet.cells[r][c].radj=old_radj;
            dfs_add_depend(sheet,old_adj,r,c);
            deleteNode(sheet.cells[r1][c1].radj,r,c);
            *v=0;
            return;
        }
        *v=1;
    }
    return;
    //update_cell(sheet," 0");
}

fn minimum(Spreadsheet *sheet,r : i32, c : i32,r1 : i32, c1 : i32,r2 : i32,c2 : i32,v: &mut i32,recalc: &mut i32){

    if (r1 > r2 || c1 > c2){
        *v = 0;
        return;
    }
    printf("%d %d %d %d %d %d\n",r,c,r1,c1,r2,c2);
    printf("%d\n",*recalc);
    if(*recalc==0){
        int prev_val = sheet.cells[r][c].value;
        Node*old_adj=sheet.cells[r][c].adj;
        Node*old_radj=sheet.cells[r][c].radj;
        Node*root_depends_on=sheet.cells[r][c].adj;
        dfs_remove_depend(sheet,root_depends_on,r,c);
        Node*root=NULL;
        
        int err=0;
        int minvalue;
        printf("re\n");
        if(!sheet.cells[r1][c1].is_error) minvalue = sheet.cells[r1][c1].value;
        else {minvalue=0;}
        for(int i = r1;i <= r2;i++){
            for(int j = c1;j <= c2;j++){
                if(sheet.cells[i][j].is_error) {err=1;}
                if(!err) {minvalue = min(minvalue,sheet.cells[i][j].value);}
                printf("%d %d %d\n",minvalue,i,j);
                root=insert(root,i,j);
                // sheet.cells[r][c].adj = insert(sheet.cells[r][c].adj,i,j);
                sheet.cells[i][j].radj = insert(sheet.cells[i][j].radj,r,c);
                
            }
        }
        sheet.cells[r][c].adj=root;
        if(check_cycle(sheet,r,c)==0){
            printf("yescyclr\n");
            sheet.cells[r][c].value = prev_val;
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet,old_adj,r,c);
            for(int k = r1;k <= r2;k++){
                for(int l = c1;l <= c2;l++){
                    deleteNode(sheet.cells[k][l].radj,r,c);
                }
            }
            // deleteNode(sheet.cells[i][j].radj,r,c);
            *v = 0;
            return;
        }
        else{
            if(!err) {sheet.cells[r][c].value = minvalue;sheet.cells[r][c].is_error=false;}
            else sheet.cells[r][c].is_error=true;
            //recalculate(sheet,r,c);
        }
        // printf()
        
        *v = 1;
        return;
    }
    else{
        int err=0;
        int minvalue;
        if(!sheet.cells[r1][c1].is_error) minvalue = sheet.cells[r1][c1].value;
        for(int i = r1;i <= r2;i++){
            for(int j = c1;j <= c2;j++){
                if(sheet.cells[i][j].is_error) {sheet.cells[r][c].is_error=true;err=1;*v = 1;return;}
                minvalue = min(minvalue,sheet.cells[i][j].value);
            }
        }
        if(!err) {sheet.cells[r][c].value = minvalue;sheet.cells[r][c].is_error=false;}

        *v = 1;
        return;
    }
    //update_cell(sheet," 0");
}

fn maximum(Spreadsheet *sheet,r : i32, c : i32,r1 : i32, c1 : i32,r2 : i32,c2 : i32,v: &mut i32,recalc: &mut i32){
    
    if (r1 > r2 || c1 > c2){
        *v = 0;
        return;
    }
    printf("%d %d %d %d %d %d\n",r,c,r1,c1,r2,c2);
    printf("%d\n",*recalc);
    if(*recalc==0){
        int err=0;
        int prev_val = sheet.cells[r][c].value;
        Node*old_adj=sheet.cells[r][c].adj;
        Node*old_radj=sheet.cells[r][c].radj;
        Node*root_depends_on=sheet.cells[r][c].adj;
        dfs_remove_depend(sheet,root_depends_on,r,c);
        Node*root=NULL;
        
        int maxvalue;
        printf("re\n");
        if(!sheet.cells[r1][c1].is_error) maxvalue = sheet.cells[r1][c1].value;
        else {maxvalue=0;}
        //if (!sheet.cells[r1][c1].is_error){maxvalue = sheet.cells[r1][c1].value;printf("1");}
        for(int i = r1;i <= r2;i++){
            for(int j = c1;j <= c2;j++){
                if(sheet.cells[i][j].is_error) {err=1;}
                if(!err) {maxvalue = max(maxvalue,sheet.cells[i][j].value);}
                root=insert(root,i,j);
                // sheet.cells[r][c].adj = insert(sheet.cells[r][c].adj,i,j);
                sheet.cells[i][j].radj = insert(sheet.cells[i][j].radj,r,c);
                
            }
        }
        // PRINTF()
        sheet.cells[r][c].adj=root;
        if(check_cycle(sheet,r,c)==0){
            printf("yescyclr\n");
            sheet.cells[r][c].value = prev_val;
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet,old_adj,r,c);
            for(int k = r1;k <= r2;k++){
                for(int l = c1;l <= c2;l++){
                    deleteNode(sheet.cells[k][l].radj,r,c);
                }
            }
            // deleteNode(sheet.cells[i][j].radj,r,c);
            *v = 0;
            return;
        }
        else{
            if(!err) {sheet.cells[r][c].value = maxvalue;sheet.cells[r][c].is_error=false;}
            else sheet.cells[r][c].is_error=true;
            recalculate(sheet,r,c);
        }
        // printf()
        
        *v = 1;
        return;
    }
    else{
        int err=0;
        int maxvalue;
        if(!sheet.cells[r1][c1].is_error) maxvalue = sheet.cells[r1][c1].value;
        for(int i = r1;i <= r2;i++){
            for(int j = c1;j <= c2;j++){
                if(sheet.cells[i][j].is_error) {sheet.cells[r][c].is_error=true;err=1;*v=1;return;}
                maxvalue = max(maxvalue,sheet.cells[i][j].value);
            }
        }
        if(!err) {sheet.cells[r][c].value = maxvalue;sheet.cells[r][c].is_error=false;}
        *v = 1;
        return;
    }
    //update_cell(sheet," 0");
}


fn summation(Spreadsheet *sheet,r : i32, c : i32,r1 : i32, c1 : i32,r2 : i32,c2 : i32,v: &mut i32,recalc: &mut i32){
    
    if (r1 > r2 || c1 > c2){
        *v = 0;
        return;
    }
   
    if(*recalc==0){
        int err=0;
        int prev_val = sheet.cells[r][c].value;
        Node*old_adj=sheet.cells[r][c].adj;
        Node*old_radj=sheet.cells[r][c].radj;
        Node*root_depends_on=sheet.cells[r][c].adj;
        dfs_remove_depend(sheet,root_depends_on,r,c);
        Node*root=NULL;
        
        
        long long int req = 0;
        for(int i = r1;i <= r2;i++){
            for(int j = c1;j <= c2;j++){
                if(sheet.cells[i][j].is_error) {err=1;}
                if(!err) {req += sheet.cells[i][j].value;}
                root=insert(root,i,j);
                // sheet.cells[r][c].adj = insert(sheet.cells[r][c].adj,i,j);
                sheet.cells[i][j].radj = insert(sheet.cells[i][j].radj,r,c);
            }
        }
        sheet.cells[r][c].adj=root;
        if(check_cycle(sheet,r,c)==0){
            sheet.cells[r][c].value = prev_val;
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet,old_adj,r,c);
            for(int k = r1;k <= r2;k++){
                for(int l = c1;l <= c2;l++){
                    deleteNode(sheet.cells[k][l].radj,r,c);
                }
            }
            // deleteNode(sheet.cells[i][j].radj,r,c);
            *v = 0;
            return;
        }
        if(check_cycle(sheet,r,c)){
            if(!err) {sheet.cells[r][c].value = req;sheet.cells[r][c].is_error=false;}
            else sheet.cells[r][c].is_error=true;
            recalculate(sheet,r,c);
        }
        // printf()
        
        *v = 1;
        return;
    }
    else{
        int err=0;
        long long int req = 0;
    for(int i = r1;i <= r2;i++){
        for(int j = c1;j <= c2;j++){
            if(sheet.cells[i][j].is_error) {sheet.cells[r][c].is_error=true;err=1;*v=1;return;}
            req += sheet.cells[i][j].value;
        }
    }
    if(!err) {sheet.cells[r][c].value = req;sheet.cells[r][c].is_error=false;}
    
    *v = 1;
    return;
    }
    
    //update_cell(sheet," 0");
}

fn average(Spreadsheet *sheet,r : i32, c : i32,r1 : i32, c1 : i32,r2 : i32,c2 : i32,v: &mut i32,int* recalc){
    
    if (r1 > r2 || c1 > c2){
        *v = 0;
        return;
    }
   
    if(*recalc==0){
        int prev_val = sheet.cells[r][c].value;
        Node*old_adj=sheet.cells[r][c].adj;
        Node*old_radj=sheet.cells[r][c].radj;
        Node*root_depends_on=sheet.cells[r][c].adj;
        dfs_remove_depend(sheet,root_depends_on,r,c);
        Node*root=NULL;
        int err=0;
        long long int req = 0;
        int count=0;
        for(int i = r1;i <= r2;i++){
            for(int j = c1;j <= c2;j++){
                if(sheet.cells[i][j].is_error) {err=1;}
                if(!err) {req += sheet.cells[i][j].value;}
                root=insert(root,i,j);
                count++;
                // sheet.cells[r][c].adj = insert(sheet.cells[r][c].adj,i,j);
                sheet.cells[i][j].radj = insert(sheet.cells[i][j].radj,r,c);
            }
        }
        sheet.cells[r][c].adj=root;
        if(check_cycle(sheet,r,c)==0){
            sheet.cells[r][c].value = prev_val;
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet,old_adj,r,c);
            for(int k = r1;k <= r2;k++){
                for(int l = c1;l <= c2;l++){
                    deleteNode(sheet.cells[k][l].radj,r,c);
                }
            }
            // deleteNode(sheet.cells[i][j].radj,r,c);
            *v = 0;
            return;
        }
        if(check_cycle(sheet,r,c)){

            if(!err) {sheet.cells[r][c].value =(int)(req/count);sheet.cells[r][c].is_error=false;}
            else {sheet.cells[r][c].is_error=true;}
            recalculate(sheet,r,c);
        }
        // printf()
        
        *v = 1;
        return;
    }
    else{
        int count=0;
        long long int req = 0;
        int err=0;
        for(int i = r1;i <= r2;i++){
            for(int j = c1;j <= c2;j++){
                if(sheet.cells[i][j].is_error) {sheet.cells[r][c].is_error=true;err=1;*v=1;return;}
                count++;
                req += sheet.cells[i][j].value;
            }
    }
    if(!err) {sheet.cells[r][c].value = (int)(req/count);sheet.cells[r][c].is_error=false;}
    *v = 1;
    return;
    }
    
    //update_cell(sheet," 0");
}


fn stdev(Spreadsheet *sheet, r : i32, c : i32, r1 : i32, c1 : i32, r2 : i32, c2 : i32, v: &mut i32,recalc: &mut i32) {

    if (r1 > r2 || c1 > c2) {
        *v = 0;
        return;
    }

    double sum = 0, sum_sq = 0;
    int count = 0;
    
    if(*recalc==0){
        int err=0;
        int prev_val = sheet.cells[r][c].value;
        Node*old_adj=sheet.cells[r][c].adj;
        Node*old_radj=sheet.cells[r][c].radj;
        Node*root_depends_on=sheet.cells[r][c].adj;
        dfs_remove_depend(sheet,root_depends_on,r,c);
        Node*root=NULL;

        for (int i = r1; i <= r2; i++) {
            for (int j = c1; j <= c2; j++) {
                if(sheet.cells[i][j].is_error) {err=1;}
                if(!err) {
                    double val = (double)sheet.cells[i][j].value;
                    sum += val;
                    sum_sq += val * val;
                } 
                
                root=insert(root,i,j);
                sheet.cells[i][j].radj = insert(sheet.cells[i][j].radj,r,c);
                count++;
            }
        }
        
        

        sheet.cells[r][c].adj=root;
        if(check_cycle(sheet,r,c)==0||count<2){
            sheet.cells[r][c].value = prev_val;
            sheet.cells[r][c].adj = old_adj;
            sheet.cells[r][c].radj = old_radj;
            dfs_add_depend(sheet,old_adj,r,c);
            for(int k = r1;k <= r2;k++){
                for(int l = c1;l <= c2;l++){
                    deleteNode(sheet.cells[k][l].radj,r,c);
                }
            }
            // deleteNode(sheet.cells[i][j].radj,r,c);
            *v = 0;
            return;
        }
        if(check_cycle(sheet,r,c)){
            if(!err){
            double mean = sum / count;
            double variance = (sum_sq / count) - (mean * mean);
            double std_dev = sqrt(variance);
        
            sheet.cells[r][c].value = (int)round(std_dev);
            sheet.cells[r][c].is_error=false;  // Store rounded value
            *v = 1;  // Indicate success
            }
            else {sheet.cells[r][c].is_error=true;}
            recalculate(sheet,r,c);
        }
        // printf()
        
        *v = 1;
        return;
    }
    
    else{
        int err=0;
        for (int i = r1; i <= r2; i++) {
            for (int j = c1; j <= c2; j++) {
                if(sheet.cells[i][j].is_error) {sheet.cells[r][c].is_error=true;err=1;*v=1;return;}
                double val = (double)sheet.cells[i][j].value; 
                sum += val;
                sum_sq += val * val;
                count++;
            }
        }

    if (count < 2) {  // Sample standard deviation requires at least 2 elements
        *v = 0;
        return;
    }
    if(!err){
       
        double mean = sum / count;
        double variance = (sum_sq / count) - (mean * mean);
        double std_dev = sqrt(variance);

        sheet.cells[r][c].value = (int)round(std_dev); 
        sheet.cells[r][c].is_error=false; // Store rounded value
    }
    *v = 1;  // Indicate success
    return;  
    }
}



fn sleep_cell(Spreadsheet *sheet, r : i32, c : i32,r1 : i32,c1 : i32, val : i32,v: &mut i32,recalc: &mut i32) {

        printf("sleep\n");
        if (r1 == -1){
            printf("sleep\n");
            Sleep(val);
        
        sheet.cells[r][c].value = val;
        *v = 1;
            return;
        }  
        else{
                if (!sheet.cells[r1][c1].is_error){
            Sleep(sheet.cells[r1][c1].value);
            sheet.cells[r][c].value = sheet.cells[r1][c1].value;}
                else{
                        sheet.cells[r][c].is_error = true;
                }
            *v = 1;
            return;
        
    }
    
}
