
use crate::spreadsheet::Spreadsheet;
use crate::depend; // added depend.rs to formula.rs

pub fn additionofcellandvalue(sheet: &mut Spreadsheet,r : i32,c: i32,r1: i32,c1: i32,val: i32,v: &mut i32,recalc: &mut i32,) {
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

pub fn additionofvalueandcell(sheet: &mut Spreadsheet, r : i32, c : i32,val : i32 , r : i322, c2 : i32,v: &mut i32,recalc: &mut i32){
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


pub fn additionwithcells(Spreadsheet *sheet, r : i32, c : i32,r : i321, c1 : i32, r : i322, c2 : i32,v: &mut i32,recalc: &mut i32){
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

pub fn additionwithvalues(Spreadsheet *sheet, r : i32, c : i32,v1 : i32,v2 : i32,v: &mut i32,recalc: &mut i32){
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
pub fn multiplicationofcellandvalue(Spreadsheet *sheet, r : i32, c : i32, r : i321, c1 : i32,val : i32,v: &mut i32,recalc: &mut i32){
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
pub fn multiplicationwithcells(Spreadsheet *sheet, r : i32, c : i32,r : i321, c1 : i32, r2 : i32, c2 : i32,v: &mut i32,recalc: &mut i32){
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
pub fn multiplicationofvalueandcell(Spreadsheet *sheet, r : i32, c : i32,val : i32 , r2 : i32, c2 : i32,v: &mut i32,recalc: &mut i32){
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
pub fn multiplicationwithvalues(Spreadsheet *sheet, r : i32, c : i32,v1 : i32,v2 : i32,v: &mut i32,recalc: &mut i32){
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

pub fn subtractionwithcells(Spreadsheet *sheet, r : i32, c : i32,r1 : i32, c1 : i32, r2 : i32, c2 : i32,v: &mut i32,int*recalc){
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
            // printf("yescycle\n");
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
pub fn subtractionwithvalues(Spreadsheet *sheet, r : i32, c : i32,v1 : i32,v2 : i32,v: &mut i32,recalc: &mut i32){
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
pub fn subtractionofcellandvalue(Spreadsheet *sheet, r : i32, c : i32, r1 : i32, c1 : i32,val : i32,v: &mut i32,recalc: &mut i32){
    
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
pub fn subtractionofvalueandcell(Spreadsheet *sheet, r : i32, c : i32,val : i32 , r2 : i32, c2 : i32,v: &mut i32,recalc: &mut i32){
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
pub fn divisionwithcells(Spreadsheet *sheet, r : i32, c : i32,r1 : i32, c1 : i32, r2 : i32, c2 : i32,v: &mut i32,recalc: &mut i32){
    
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
pub fn divisionofcellandvalue(Spreadsheet *sheet, r : i32, c : i32, r1 : i32, c1 : i32,val : i32,v: &mut i32,recalc: &mut i32){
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
pub fn divisionofvalueandcell(Spreadsheet *sheet, r : i32, c : i32,val : i32 , r2 : i32, c2 : i32,v: &mut i32,recalc: &mut i32){
    
    //update_cell(sheet," 0");
    // printf("value of cell %d\n",sheet.cells[r2][c2].value);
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
pub fn divisionofvalues(Spreadsheet *sheet, r : i32,c : i32, v1 : i32,v2 : i32,v: &mut i32,recalc: &mut i32){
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

pub fn assign_value(sheet: &mut Spreadsheet, r: i32, c: i32, val: i32, v: &mut i32, recalc: &mut i32) {
    sheet.cells[r as usize][c as usize].value = val;
    sheet.cells[r as usize][c as usize].is_error = false;
    
    if *recalc == 0 {
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        sheet.cells[r as usize][c as usize].adj = None;
        recalculate(sheet, r, c);
    }
    
    *v = 1;
}

pub fn assign_cell(sheet: &mut Spreadsheet, r: i32, c: i32, r1: i32, c1: i32, v: &mut i32, recalc: &mut i32) {
    if *recalc == 1 {
        if sheet.cells[r1 as usize][c1 as usize].is_error {
            sheet.cells[r as usize][c as usize].is_error = true;
        } else {
            sheet.cells[r as usize][c as usize].value = sheet.cells[r1 as usize][c1 as usize].value;
            sheet.cells[r as usize][c as usize].is_error = false;
        }
        *v = 1;
    } else {
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);

        let mut root = None;
        root = insert(root, r1, c1);
        
        sheet.cells[r1 as usize][c1 as usize].radj = insert(
            sheet.cells[r1 as usize][c1 as usize].radj.clone(),
            r,
            c
        );
        sheet.cells[r as usize][c as usize].adj = root;

        if check_cycle(sheet, r, c) {
            if sheet.cells[r1 as usize][c1 as usize].is_error {
                sheet.cells[r as usize][c as usize].is_error = true;
            } else {
                sheet.cells[r as usize][c as usize].value = sheet.cells[r1 as usize][c1 as usize].value;
                sheet.cells[r as usize][c as usize].is_error = false;
            }
            recalculate(sheet, r, c);
        } else {
            sheet.cells[r as usize][c as usize].adj = old_adj;
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &sheet.cells[r as usize][c as usize].adj, r, c);
            delete_node(&mut sheet.cells[r1 as usize][c1 as usize].radj, r, c);
            *v = 0;
            return;
        }
        *v = 1;
    }
}

pub fn minimum(sheet: &mut Spreadsheet, r: i32, c: i32, r1: i32, c1: i32, r2: i32, c2: i32, v: &mut i32, recalc: &mut i32) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    println!("{} {} {} {} {} {}", r, c, r1, c1, r2, c2);
    println!("{}", *recalc);

    if *recalc == 0 {
        let prev_val = sheet.cells[r as usize][c as usize].value;
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        let mut root = None;
        
        let mut err = false;
        let mut minvalue = if !sheet.cells[r1 as usize][c1 as usize].is_error {
            sheet.cells[r1 as usize][c1 as usize].value
        } else {
            0
        };

        println!("re");

        for i in r1..=r2 {
            for j in c1..=c2 {
                if sheet.cells[i as usize][j as usize].is_error {
                    err = true;
                }
                if !err {
                    minvalue = minvalue.min(sheet.cells[i as usize][j as usize].value);
                }
                println!("{} {} {}", minvalue, i, j);
                root = insert(root, i, j);
                sheet.cells[i as usize][j as usize].radj = insert(
                    sheet.cells[i as usize][j as usize].radj.clone(),
                    r,
                    c
                );
            }
        }

        sheet.cells[r as usize][c as usize].adj = root;

        if !check_cycle(sheet, r, c) {
            println!("yescyclr");
            sheet.cells[r as usize][c as usize].value = prev_val;
            sheet.cells[r as usize][c as usize].adj = old_adj;
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &old_adj, r, c);

            for k in r1..=r2 {
                for l in c1..=c2 {
                    delete_node(&mut sheet.cells[k as usize][l as usize].radj, r, c);
                }
            }
            *v = 0;
            return;
        } else {
            if !err {
                sheet.cells[r as usize][c as usize].value = minvalue;
                sheet.cells[r as usize][c as usize].is_error = false;
            } else {
                sheet.cells[r as usize][c as usize].is_error = true;
            }
        }

        *v = 1;
    } else {
        let mut err = false;
        let mut minvalue = if !sheet.cells[r1 as usize][c1 as usize].is_error {
            sheet.cells[r1 as usize][c1 as usize].value
        } else {
            0
        };

        for i in r1..=r2 {
            for j in c1..=c2 {
                if sheet.cells[i as usize][j as usize].is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                    err = true;
                    *v = 1;
                    return;
                }
                minvalue = minvalue.min(sheet.cells[i as usize][j as usize].value);
            }
        }

        if !err {
            sheet.cells[r as usize][c as usize].value = minvalue;
            sheet.cells[r as usize][c as usize].is_error = false;
        }

        *v = 1;
    }
}
pub fn maximum(sheet: &mut Spreadsheet, r: i32, c: i32, r1: i32, c1: i32, r2: i32, c2: i32, v: &mut i32, recalc: &mut i32) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    println!("{} {} {} {} {} {}", r, c, r1, c1, r2, c2);
    println!("{}", *recalc);

    if *recalc == 0 {
        let mut err = false;
        let prev_val = sheet.cells[r as usize][c as usize].value;
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        let mut root = None;

        let mut maxvalue = if !sheet.cells[r1 as usize][c1 as usize].is_error {
            sheet.cells[r1 as usize][c1 as usize].value
        } else {
            0
        };
        println!("re");

        for i in r1..=r2 {
            for j in c1..=c2 {
                if sheet.cells[i as usize][j as usize].is_error {
                    err = true;
                }
                if !err {
                    maxvalue = maxvalue.max(sheet.cells[i as usize][j as usize].value);
                }
                root = insert(root, i, j);
                sheet.cells[i as usize][j as usize].radj = insert(
                    sheet.cells[i as usize][j as usize].radj.clone(),r,c);
            }
        }

        sheet.cells[r as usize][c as usize].adj = root;

        if !check_cycle(sheet, r, c) {
            println!("yescyclr");
            sheet.cells[r as usize][c as usize].value = prev_val;
            sheet.cells[r as usize][c as usize].adj = old_adj;
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &old_adj, r, c);

            for k in r1..=r2 {
                for l in c1..=c2 {
                    delete_node(&mut sheet.cells[k as usize][l as usize].radj, r, c);
                }
            }
            *v = 0;
            return;
        } else {
            if !err {
                sheet.cells[r as usize][c as usize].value = maxvalue;
                sheet.cells[r as usize][c as usize].is_error = false;
            } else {
                sheet.cells[r as usize][c as usize].is_error = true;
            }
            recalculate(sheet, r, c);
        }

        *v = 1;
    } else {
        let mut err = false;
        let mut maxvalue = if !sheet.cells[r1 as usize][c1 as usize].is_error {
            sheet.cells[r1 as usize][c1 as usize].value
        } else {
            0
        };

        for i in r1..=r2 {
            for j in c1..=c2 {
                if sheet.cells[i as usize][j as usize].is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                    err = true;
                    *v = 1;
                    return;
                }
                maxvalue = maxvalue.max(sheet.cells[i as usize][j as usize].value);
            }
        }

        if !err {
            sheet.cells[r as usize][c as usize].value = maxvalue;
            sheet.cells[r as usize][c as usize].is_error = false;
        }
        *v = 1;
    }
}
pub fn summation(sheet: &mut Spreadsheet, r: i32, c: i32, r1: i32, c1: i32, r2: i32, c2: i32, v: &mut i32, recalc: &mut i32) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    if *recalc == 0 {
        let mut err = false;
        let prev_val = sheet.cells[r as usize][c as usize].value;
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        let mut root = None;

        let mut req: i64 = 0;
        for i in r1..=r2 {
            for j in c1..=c2 {
                if sheet.cells[i as usize][j as usize].is_error {
                    err = true;
                }
                if !err {
                    req += sheet.cells[i as usize][j as usize].value as i64;
                }
                root = insert(root, i, j);
                sheet.cells[i as usize][j as usize].radj = insert(
                    sheet.cells[i as usize][j as usize].radj.clone(),
                    r,
                    c
                );
            }
        }

        sheet.cells[r as usize][c as usize].adj = root;

        if !check_cycle(sheet, r, c) {
            sheet.cells[r as usize][c as usize].value = prev_val;
            sheet.cells[r as usize][c as usize].adj = old_adj;
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &old_adj, r, c);
            
            for k in r1..=r2 {
                for l in c1..=c2 {
                    delete_node(&mut sheet.cells[k as usize][l as usize].radj, r, c);
                }
            }
            *v = 0;
            return;
        }

        if check_cycle(sheet, r, c) {
            if !err {
                sheet.cells[r as usize][c as usize].value = req as i32;
                sheet.cells[r as usize][c as usize].is_error = false;
            } else {
                sheet.cells[r as usize][c as usize].is_error = true;
            }
            recalculate(sheet, r, c);
        }

        *v = 1;
    } else {
        let mut err = false;
        let mut req: i64 = 0;

        for i in r1..=r2 {
            for j in c1..=c2 {
                if sheet.cells[i as usize][j as usize].is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                    err = true;
                    *v = 1;
                    return;
                }
                req += sheet.cells[i as usize][j as usize].value as i64;
            }
        }

        if !err {
            sheet.cells[r as usize][c as usize].value = req as i32;
            sheet.cells[r as usize][c as usize].is_error = false;
        }

        *v = 1;
    }
}

pub fn average(sheet: &mut Spreadsheet, r: i32, c: i32, r1: i32, c1: i32, r2: i32, c2: i32, v: &mut i32, recalc: &mut i32) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    if *recalc == 0 {
        let prev_val = sheet.cells[r as usize][c as usize].value;
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        let mut root = None;
        let mut err = false;
        let mut req: i64 = 0;
        let mut count = 0;

        for i in r1..=r2 {
            for j in c1..=c2 {
                if sheet.cells[i as usize][j as usize].is_error {
                    err = true;
                }
                if !err {
                    req += sheet.cells[i as usize][j as usize].value as i64;
                }
                root = insert(root, i, j);
                count += 1;
                sheet.cells[i as usize][j as usize].radj = insert(
                    sheet.cells[i as usize][j as usize].radj.clone(),
                    r,
                    c
                );
            }
        }

        sheet.cells[r as usize][c as usize].adj = root;

        if !check_cycle(sheet, r, c) {
            sheet.cells[r as usize][c as usize].value = prev_val;
            sheet.cells[r as usize][c as usize].adj = old_adj;
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &old_adj, r, c);
            
            for k in r1..=r2 {
                for l in c1..=c2 {
                    delete_node(&mut sheet.cells[k as usize][l as usize].radj, r, c);
                }
            }
            *v = 0;
            return;
        }

        if check_cycle(sheet, r, c) {
            if !err {
                sheet.cells[r as usize][c as usize].value = (req / count as i64) as i32;
                sheet.cells[r as usize][c as usize].is_error = false;
            } else {
                sheet.cells[r as usize][c as usize].is_error = true;
            }
            recalculate(sheet, r, c);
        }

        *v = 1;
    } else {
        let mut count = 0;
        let mut req: i64 = 0;
        let mut err = false;

        for i in r1..=r2 {
            for j in c1..=c2 {
                if sheet.cells[i as usize][j as usize].is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                    err = true;
                    *v = 1;
                    return;
                }
                count += 1;
                req += sheet.cells[i as usize][j as usize].value as i64;
            }
        }

        if !err {
            sheet.cells[r as usize][c as usize].value = (req / count as i64) as i32;
            sheet.cells[r as usize][c as usize].is_error = false;
        }
        *v = 1;
    }
}

pub fn stdev(sheet: &mut Spreadsheet, r: i32, c: i32, r1: i32, c1: i32, r2: i32, c2: i32, v: &mut i32, recalc: &mut i32) {
    if r1 > r2 || c1 > c2 {
        *v = 0;
        return;
    }

    let mut sum = 0.0f64;
    let mut sum_sq = 0.0f64;
    let mut count = 0;

    if *recalc == 0 {
        let mut err = false;
        let prev_val = sheet.cells[r as usize][c as usize].value;
        let old_adj = sheet.cells[r as usize][c as usize].adj.clone();
        let old_radj = sheet.cells[r as usize][c as usize].radj.clone();
        let root_depends_on = sheet.cells[r as usize][c as usize].adj.clone();
        dfs_remove_depend(sheet, &root_depends_on, r, c);
        let mut root = None;

        for i in r1..=r2 {
            for j in c1..=c2 {
                if sheet.cells[i as usize][j as usize].is_error {
                    err = true;
                }
                if !err {
                    let val = sheet.cells[i as usize][j as usize].value as f64;
                    sum += val;
                    sum_sq += val * val;
                }
                
                root = insert(root, i, j);
                sheet.cells[i as usize][j as usize].radj = insert(
                    sheet.cells[i as usize][j as usize].radj.clone(),
                    r,
                    c
                );
                count += 1;
            }
        }

        sheet.cells[r as usize][c as usize].adj = root;
        
        if !check_cycle(sheet, r, c) || count < 2 {
            sheet.cells[r as usize][c as usize].value = prev_val;
            sheet.cells[r as usize][c as usize].adj = old_adj;
            sheet.cells[r as usize][c as usize].radj = old_radj;
            dfs_add_depend(sheet, &old_adj, r, c);
            
            for k in r1..=r2 {
                for l in c1..=c2 {
                    delete_node(&mut sheet.cells[k as usize][l as usize].radj, r, c);
                }
            }
            *v = 0;
            return;
        }

        if check_cycle(sheet, r, c) {
            if !err {
                let mean = sum / count as f64;
                let variance = (sum_sq / count as f64) - (mean * mean);
                let std_dev = variance.sqrt();
                
                sheet.cells[r as usize][c as usize].value = std_dev.round() as i32;
                sheet.cells[r as usize][c as usize].is_error = false;
                *v = 1;
            } else {
                sheet.cells[r as usize][c as usize].is_error = true;
            }
            recalculate(sheet, r, c);
        }
        
        *v = 1;
    } else {
        let mut err = false;
        for i in r1..=r2 {
            for j in c1..=c2 {
                if sheet.cells[i as usize][j as usize].is_error {
                    sheet.cells[r as usize][c as usize].is_error = true;
                    err = true;
                    *v = 1;
                    return;
                }
                let val = sheet.cells[i as usize][j as usize].value as f64;
                sum += val;
                sum_sq += val * val;
                count += 1;
            }
        }

        if count < 2 {
            *v = 0;
            return;
        }

        if !err {
            let mean = sum / count as f64;
            let variance = (sum_sq / count as f64) - (mean * mean);
            let std_dev = variance.sqrt();

            sheet.cells[r as usize][c as usize].value = std_dev.round() as i32;
            sheet.cells[r as usize][c as usize].is_error = false;
        }
        *v = 1;
    }
}

pub fn sleep_cell(Spreadsheet *sheet, r : i32, c : i32,r1 : i32,c1 : i32, val : i32,v: &mut i32,recalc: &mut i32) {

        // printf("sleep\n");
        if (r1 == -1){
            // printf("sleep\n");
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
